//! Upload of a spreadsheet in the export layout (`DATA;TYP;KATEGORIA;ILOŚĆ;
//! OSOBA;WSPÓLNE;OPIS`), for people who kept their budget in a sheet before
//! using the app. The OSOBA column is ignored: every row is taken.

use std::collections::{BTreeMap, HashMap};

use anyhow::{bail, Result};
use rusqlite::params;

use crate::{
    import::clean::{normalize, polish_date_to_iso, split_fields},
    ledger::{
        categories::{self, FALLBACK_EXPENSE, FALLBACK_INCOME, INTERNAL},
        imports::ImportReport,
        sheet::parse_csv_with,
    },
    storage::db::{now, Db},
};

/// Bank label stored with the upload, shown as-is on the Uploads screen.
const SOURCE: &str = "Spreadsheet";

/// Where a spreadsheet category lands, looked up ignoring case and accents.
/// Names of the app's own categories need no entry. `None` means "the generic
/// category for that sign".
const CATEGORY_MAP: &[(&str, Option<&str>)] = &[
    ("mieszkanie", Some("Mieszkanie")),
    ("czynsz", Some("Mieszkanie")),
    ("dom", Some("Mieszkanie")),
    ("chemia", Some("Mieszkanie")),
    ("zywnosc", Some("Żywność")),
    ("internet", Some("Media i internet")),
    ("prad", Some("Media i internet")),
    ("transport", Some("Transport")),
    ("zdrowie", Some("Zdrowie")),
    ("uroda", Some("Uroda i higiena")),
    ("odziez i dodatki", Some("Odzież")),
    ("ubrania", Some("Odzież")),
    ("rozrywka", Some("Rozrywka")),
    ("rozrywka i wypoczynek", Some("Rozrywka")),
    ("wakacje", Some("Wakacje")),
    ("dzieci", Some("Dzieci")),
    ("edukacja", Some("Edukacja")),
    ("dla innych", Some("Prezenty i okazje")),
    ("wesele", Some("Prezenty i okazje")),
    ("rachunki i oplaty", Some("Rachunki i opłaty")),
    ("praca", Some("Wynagrodzenie")),
    ("wplywy wewnetrzne", Some(INTERNAL)),
    ("wplywy zewnetrzne", None),
    ("inne", None),
];

/// Too vague to map: the merchant in the description decides, else "Other".
const BY_DESCRIPTION: &[&str] = &["wydatki biezace"];

/// Where the table sits in the file: its delimiter (`;` or `,`) and how many
/// empty columns come before `DATA`, as when the sheet's table starts in column B.
fn layout(text: &str) -> (char, usize) {
    let header = text
        .lines()
        .map(|line| line.trim_start_matches('\u{feff}'))
        .find(|line| normalize(line).starts_with("data typ kategoria"))
        .unwrap_or_default();
    let delimiter = if split_fields(header, ',').len() > split_fields(header, ';').len() { ',' } else { ';' };
    let skip = split_fields(header, delimiter).iter().position(|field| normalize(field) == "data").unwrap_or_default();
    (delimiter, skip)
}

/// The delimiter of the file: `;` or `,`, whichever the header line uses.
pub fn detect_delimiter(text: &str) -> char {
    layout(text).0
}

/// The app category for a spreadsheet category, when we know one.
fn map_category(known: &[String], sheet_category: &str) -> Option<Option<String>> {
    let key = normalize(sheet_category);
    if let Some(name) = known.iter().find(|name| normalize(name) == key) {
        return Some(Some(name.clone()));
    }
    CATEGORY_MAP.iter().find(|(name, _)| *name == key).map(|(_, target)| target.map(str::to_string))
}

fn decided_by_description(sheet_category: &str) -> bool {
    BY_DESCRIPTION.contains(&normalize(sheet_category).as_str())
}

/// Whether the text is a spreadsheet in the export layout, judged by its header.
pub fn is_sheet(text: &str) -> bool {
    text.lines()
        .take(30)
        .map(|line| line.trim_start_matches('\u{feff}'))
        .any(|line| normalize(line).starts_with("data typ kategoria ilosc osoba"))
}

/// Adds every row of the spreadsheet to the ledger; shared rows stay shared.
/// Rows that are already there are skipped, so uploading the file twice is safe.
pub fn import_sheet(db: &Db, file_name: &str, text: &str) -> Result<ImportReport> {
    let (delimiter, skip) = layout(text);
    let (rows, unreadable) = parse_csv_with(text, delimiter, skip);
    if rows.is_empty() {
        bail!("No transactions found in this spreadsheet");
    }

    let known: Vec<String> = categories::list(db)?.into_iter().map(|category| category.name).collect();
    let date_from = rows.iter().map(|row| row.date.as_str()).min().map(str::to_string);
    let date_to = rows.iter().map(|row| row.date.as_str()).max().map(str::to_string);

    let (import_id, new, unmapped) = db.with(|conn| {
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO imports (file_name, bank, imported_at, row_count, new_count, duplicate_count, date_from, date_to)
             VALUES (?1, ?2, ?3, ?4, 0, 0, ?5, ?6)",
            params![file_name, SOURCE, now(), rows.len() as i64, date_from, date_to],
        )?;
        let import_id = tx.last_insert_rowid();

        let mut seen: HashMap<String, u32> = HashMap::new();
        let mut unmapped: BTreeMap<String, usize> = BTreeMap::new();
        let mut new = 0;
        for row in &rows {
            let base = format!("sheet|{}|{}|{}", row.date, row.amount_cents, row.description);
            let occurrence = seen.entry(base.clone()).or_insert(0);
            *occurrence += 1;
            let fingerprint = format!("{base}#{occurrence}");

            let wanted_category = match map_category(&known, &row.category) {
                Some(Some(name)) => name,
                Some(None) => if row.amount_cents < 0 { FALLBACK_EXPENSE } else { FALLBACK_INCOME }.to_string(),
                None if decided_by_description(&row.category) => {
                    categories::guess(&row.description, row.amount_cents, None).category
                }
                None => {
                    *unmapped.entry(row.category.clone()).or_insert(0) += 1;
                    categories::guess(&row.description, row.amount_cents, None).category
                }
            };
            let category = categories::valid_or_fallback(&tx, row.amount_cents, &wanted_category)?;
            let search_text = normalize(&row.description);

            new += tx.execute(
                "INSERT OR IGNORE INTO transactions
                    (import_id, fingerprint, date, amount_cents, description, raw_description, search_text, category, shared)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8)",
                params![
                    import_id,
                    fingerprint,
                    row.date,
                    row.amount_cents,
                    row.description,
                    search_text,
                    category,
                    i64::from(row.shared)
                ],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO import_rows (import_id, transaction_id)
                 SELECT ?1, id FROM transactions WHERE fingerprint = ?2",
                params![import_id, fingerprint],
            )?;
        }

        if new == 0 {
            tx.rollback()?;
            return Ok((None, 0, unmapped));
        }
        tx.execute(
            "UPDATE imports SET new_count = ?1, duplicate_count = ?2 WHERE id = ?3",
            params![new as i64, (rows.len() - new) as i64, import_id],
        )?;
        tx.commit()?;
        Ok((Some(import_id), new, unmapped))
    })?;

    // Lines that look like a transaction (they start with a date) but could not
    // be read; blank rows and titles are not worth mentioning.
    let broken: Vec<String> = unreadable
        .iter()
        .filter(|fields| polish_date_to_iso(&fields[0]).is_some())
        .map(|fields| format!("{} {}", fields[0].trim(), fields.get(6).map_or("", |text| text.trim())))
        .collect();
    let mut warnings = Vec::new();
    if !broken.is_empty() && new > 0 {
        let shown: Vec<&str> = broken.iter().take(5).map(String::as_str).collect();
        let more = if broken.len() > 5 { ", …" } else { "" };
        warnings.push(format!(
            "{} {} could not be read and {} skipped (check the date, type and amount): {}{more}.",
            broken.len(),
            if broken.len() == 1 { "row" } else { "rows" },
            if broken.len() == 1 { "was" } else { "were" },
            shown.join("; ")
        ));
    }
    if !(unmapped.is_empty() || new == 0) {
        let list: Vec<String> = unmapped.iter().map(|(name, count)| format!("{name} ({count})")).collect();
        warnings.push(format!(
            "Categories without a match were placed by merchant name, otherwise under Other: {}.",
            list.join(", ")
        ));
    }
    Ok(ImportReport {
        import_id,
        file_name: file_name.to_string(),
        row_count: rows.len(),
        new_count: new,
        duplicate_count: rows.len() - new,
        warnings,
    })
}
