use crate::import::{
    amount::{format_amount, parse_amount_cents},
    clean::{collapse, iso_date_to_polish, normalize, polish_date_to_iso, split_fields},
};

/// Columns of the shared spreadsheet, in order.
pub const HEADER: [&str; 7] = ["DATA", "TYP", "KATEGORIA", "ILOŚĆ", "OSOBA", "WSPÓLNE", "OPIS"];

const EXPENSE: &str = "Wydatek";
const INCOME: &str = "Przychód";

/// One row of the shared spreadsheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetRow {
    /// `yyyy-mm-dd`.
    pub date: String,
    /// Negative for expenses; the sheet itself stores the absolute value.
    pub amount_cents: i64,
    pub category: String,
    pub person: String,
    pub shared: bool,
    pub description: String,
}

/// Stops spreadsheets from running text such as `=1+1` as a formula.
fn safe(text: &str) -> String {
    if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_string()
    }
}

fn unsafe_prefix(text: &str) -> String {
    match text.strip_prefix('\'') {
        Some(rest) if rest.starts_with(['=', '+', '-', '@']) => rest.to_string(),
        _ => text.to_string(),
    }
}

fn quote(field: &str) -> String {
    if field.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// The rows as a file the spreadsheet accepts: semicolon separated, decimal
/// comma, `dd.mm.yyyy` dates, UTF-8 with a byte order mark so Excel keeps the
/// Polish letters.
pub fn to_csv(rows: &[SheetRow], with_header: bool) -> String {
    let mut lines: Vec<String> = Vec::with_capacity(rows.len() + 1);
    if with_header {
        lines.push(HEADER.join(";"));
    }
    for row in rows {
        let fields = [
            iso_date_to_polish(&row.date).unwrap_or_else(|| row.date.clone()),
            if row.amount_cents < 0 { EXPENSE } else { INCOME }.to_string(),
            safe(&row.category),
            format_amount(row.amount_cents),
            safe(&row.person),
            if row.shared { "Tak" } else { "Nie" }.to_string(),
            safe(&row.description),
        ];
        lines.push(fields.iter().map(|field| quote(field)).collect::<Vec<_>>().join(";"));
    }

    let mut text = String::from('\u{feff}');
    for line in lines {
        text.push_str(&line);
        text.push_str("\r\n");
    }
    text
}

/// Reads rows written by [`to_csv`] (or typed into the spreadsheet). Returns
/// the rows and how many lines could not be understood. A header line and
/// blank lines are skipped.
pub fn parse_csv(text: &str) -> (Vec<SheetRow>, usize) {
    let (rows, unreadable) = parse_csv_with(text, ';', 0);
    (rows, unreadable.len())
}

/// [`parse_csv`] for files with another delimiter, such as the comma many
/// spreadsheet apps write, and for sheets whose table starts `skip` columns in.
/// The lines that could not be understood come back as their fields.
pub fn parse_csv_with(text: &str, delimiter: char, skip: usize) -> (Vec<SheetRow>, Vec<Vec<String>>) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows = Vec::new();
    let mut unreadable = Vec::new();

    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<String> = split_fields(line, delimiter).into_iter().skip(skip).collect();
        if fields.first().is_some_and(|first| first.trim().eq_ignore_ascii_case("DATA")) {
            continue;
        }

        let row = (fields.len() >= 7)
            .then(|| {
                let date = polish_date_to_iso(&fields[0])?;
                let kind = normalize(&fields[1]);
                let amount = parse_amount_cents(&fields[3])?.abs();
                let amount_cents = if kind.starts_with("wyd") {
                    -amount
                } else if kind.starts_with("przych") {
                    amount
                } else {
                    return None;
                };
                Some(SheetRow {
                    date,
                    amount_cents,
                    category: unsafe_prefix(collapse(&fields[2]).as_str()),
                    person: unsafe_prefix(collapse(&fields[4]).as_str()),
                    shared: normalize(&fields[5]) == "tak",
                    description: unsafe_prefix(collapse(&fields[6]).as_str()),
                })
            })
            .flatten();

        match row {
            Some(row) => rows.push(row),
            None => unreadable.push(fields),
        }
    }
    (rows, unreadable)
}
