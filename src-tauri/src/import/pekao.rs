use anyhow::{bail, Result};

use crate::import::{
    amount::parse_amount_cents,
    clean::{collapse, join_parts, normalize, polish_date_to_iso, rows, split_fields},
    ParsedFile, ParsedTransaction,
};

/// Titles that carry no information: masked card numbers and BLIK references.
fn meaningful_title(title: &str) -> String {
    let title = collapse(title);
    let masked = title.chars().all(|ch| ch == '*' || ch.is_ascii_digit() || ch == ' ');
    if title.is_empty() || masked || title.to_uppercase().starts_with("BLIK REF") {
        String::new()
    } else {
        title
    }
}

/// Parses a Pekao account history export. Columns are found by header name.
pub fn parse(text: &str) -> Result<ParsedFile> {
    let mut lines = text.lines();
    let header = lines
        .by_ref()
        .map(|line| split_fields(line, ';').iter().map(|name| normalize(name)).collect::<Vec<_>>())
        .find(|names| names.first().is_some_and(|name| name == "data ksiegowania"));
    let Some(header) = header else {
        bail!("No transactions found. This does not look like a Pekao statement export.");
    };

    let column = |name: &str| header.iter().position(|candidate| candidate == name);
    let (Some(date), Some(party), Some(title), Some(amount), Some(currency)) = (
        column("data ksiegowania"),
        column("nadawca odbiorca"),
        column("tytulem"),
        column("kwota operacji"),
        column("waluta"),
    ) else {
        bail!("The Pekao export is missing some of the expected columns.");
    };
    let reference = column("numer referencyjny");
    let category = column("kategoria");

    let mut transactions = Vec::new();
    let (mut unreadable, mut foreign) = (0, 0);

    for line in lines.filter(|line| !line.trim().is_empty()) {
        let fields = split_fields(line, ';');
        let get = |index: usize| fields.get(index).map(|field| field.trim()).unwrap_or_default();

        let (Some(date), Some(amount_cents)) = (polish_date_to_iso(get(date)), parse_amount_cents(get(amount))) else {
            unreadable += 1;
            continue;
        };
        if !get(currency).eq_ignore_ascii_case("PLN") {
            foreign += 1;
            continue;
        }

        transactions.push(ParsedTransaction {
            date,
            amount_cents,
            description: join_parts(&collapse(get(party)), &meaningful_title(get(title))),
            bank_category: category.map(|index| get(index).to_string()).filter(|value| !value.is_empty()),
            unique: reference.map(|index| get(index).trim_matches('\'').to_string()).unwrap_or_default(),
        });
    }

    let mut warnings = Vec::new();
    if unreadable > 0 {
        warnings.push(format!("{} could not be read and were skipped.", rows(unreadable)));
    }
    if foreign > 0 {
        warnings.push(format!("{} in other currencies than PLN were skipped.", rows(foreign)));
    }
    if transactions.is_empty() && warnings.is_empty() {
        bail!("The file has no transactions.");
    }
    Ok(ParsedFile { transactions, warnings })
}
