use anyhow::{bail, Result};

use crate::import::{
    amount::parse_amount_cents,
    clean::{collapse, is_iso_date, join_parts, normalize, rows, split_fields, strip_transaction_date},
    ParsedFile, ParsedTransaction,
};

const INTERNAL_TRANSFER: &str = "Przelew wewnętrzny";

/// Removes the trailing "/CITY" mBank appends to card merchants.
fn strip_city(title: &str) -> String {
    match title.rsplit_once('/') {
        Some((head, city))
            if !head.trim().is_empty() && city.trim().len() <= 25 && !city.chars().any(|c| c.is_ascii_digit()) =>
        {
            collapse(head)
        }
        _ => title.to_string(),
    }
}

/// Parses an mBank "Elektroniczne zestawienie operacji" export. Rows are the
/// lines that start with a date; everything else (account details, summary)
/// is ignored.
pub fn parse(text: &str) -> Result<ParsedFile> {
    let mut transactions = Vec::new();
    let mut unreadable = 0;

    for line in text.lines() {
        let fields = split_fields(line, ';');
        let Some(date) = fields.first().map(|field| field.trim()) else { continue };
        if fields.len() < 7 || !is_iso_date(date) {
            continue;
        }

        let Some(amount_cents) = parse_amount_cents(&fields[6]) else {
            unreadable += 1;
            continue;
        };

        let operation = collapse(&fields[2]);
        let operation_key = normalize(&operation);
        let mut title = strip_transaction_date(&fields[3]);
        if operation_key.contains("zakup przy uzyciu karty") {
            title = strip_city(&title);
        }

        let mut description = join_parts(&collapse(&fields[4]), &title);
        if description.is_empty() {
            description = operation.clone();
        }

        transactions.push(ParsedTransaction {
            date: date.to_string(),
            amount_cents,
            description,
            bank_category: operation_key.contains("przelew wewnetrzny").then(|| INTERNAL_TRANSFER.to_string()),
            unique: fields.get(7).map(|balance| collapse(balance)).unwrap_or_default(),
        });
    }

    if transactions.is_empty() {
        bail!("No transactions found. This does not look like an mBank statement export.");
    }

    let mut warnings = Vec::new();
    if unreadable > 0 {
        warnings.push(format!("{} could not be read and were skipped.", rows(unreadable)));
    }
    Ok(ParsedFile { transactions, warnings })
}
