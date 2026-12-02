use std::{collections::HashMap, path::Path};

use anyhow::{bail, Context, Result};
use rusqlite::params;
use serde::Serialize;

use crate::{
    import::{self, clean::collapse, clean::normalize, clean::rule_key, decode::decode, Bank},
    ledger::{categories, manual, rules, sheet_import},
    storage::db::{now, Db},
};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImportRecord {
    pub id: i64,
    pub file_name: String,
    pub bank: String,
    pub imported_at: String,
    pub row_count: i64,
    pub new_count: i64,
    pub duplicate_count: i64,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// What an upload did. `import_id` is empty when every row was already known.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub import_id: Option<i64>,
    pub file_name: String,
    pub row_count: usize,
    pub new_count: usize,
    pub duplicate_count: usize,
    pub warnings: Vec<String>,
}

/// Imports statement text. Rows already imported from an earlier (possibly
/// overlapping) file are skipped, so uploading the same period twice is safe.
pub fn import_text(db: &Db, bank: Bank, file_name: &str, text: &str) -> Result<ImportReport> {
    let parsed = import::parse(bank, text)?;
    let row_count = parsed.transactions.len();
    let date_from = parsed.transactions.iter().map(|t| t.date.as_str()).min().map(str::to_string);
    let date_to = parsed.transactions.iter().map(|t| t.date.as_str()).max().map(str::to_string);

    let (import_id, new_count) = db.with(|conn| {
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO imports (file_name, bank, imported_at, row_count, new_count, duplicate_count, date_from, date_to)
             VALUES (?1, ?2, ?3, ?4, 0, 0, ?5, ?6)",
            params![file_name, bank.id(), now(), row_count as i64, date_from, date_to],
        )?;
        let import_id = tx.last_insert_rowid();

        let mut seen: HashMap<String, u32> = HashMap::new();
        let mut new_count = 0;
        for item in &parsed.transactions {
            let base = format!("{}|{}|{}|{}|{}", bank.id(), item.date, item.amount_cents, item.description, item.unique);
            let occurrence = seen.entry(base.clone()).or_insert(0);
            *occurrence += 1;
            let fingerprint = format!("{base}#{occurrence}");

            let key = rule_key(&item.description);
            let remembered = if key.is_empty() { None } else { rules::lookup(&tx, &key)? };
            let guess = categories::guess(&item.description, item.amount_cents, item.bank_category.as_deref());
            let wanted = remembered.as_ref().map_or(guess.category.as_str(), |rule| rule.category.as_str());
            let category = categories::valid_or_fallback(&tx, item.amount_cents, wanted)?;
            let description = guess.merchant.unwrap_or_else(|| item.description.clone());
            let search_text = normalize(&format!("{description} {}", item.description));

            let inserted = tx.execute(
                "INSERT OR IGNORE INTO transactions
                    (import_id, fingerprint, date, amount_cents, description, raw_description, search_text, category)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    import_id,
                    fingerprint,
                    item.date,
                    item.amount_cents,
                    description,
                    item.description,
                    search_text,
                    category
                ],
            )?;
            new_count += inserted;

            // Link the upload to the row whether it is new or already known.
            tx.execute(
                "INSERT OR IGNORE INTO import_rows (import_id, transaction_id)
                 SELECT ?1, id FROM transactions WHERE fingerprint = ?2",
                params![import_id, fingerprint],
            )?;
        }

        if new_count == 0 {
            tx.rollback()?;
            return Ok((None, 0));
        }
        tx.execute(
            "UPDATE imports SET new_count = ?1, duplicate_count = ?2 WHERE id = ?3",
            params![new_count as i64, (row_count - new_count) as i64, import_id],
        )?;
        tx.commit()?;
        Ok((Some(import_id), new_count))
    })?;

    Ok(ImportReport {
        import_id,
        file_name: file_name.to_string(),
        row_count,
        new_count,
        duplicate_count: row_count - new_count,
        warnings: parsed.warnings,
    })
}

/// Reads a statement file from disk and imports it for the chosen bank. A file
/// from the other supported bank is rejected with a hint instead of misread.
pub fn import_file(db: &Db, bank: Bank, path: &Path) -> Result<ImportReport> {
    let bytes = std::fs::read(path).with_context(|| format!("Could not read {}", path.display()))?;
    let text = decode(&bytes);
    let file_name =
        path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| "statement.csv".into());

    // A spreadsheet in the export layout is not a bank statement, whichever
    // bank is chosen.
    if sheet_import::is_sheet(&text) {
        return sheet_import::import_sheet(db, &file_name, &text);
    }

    if let Some(detected) = import::detect(&text) {
        if detected != bank {
            bail!(
                "This looks like a {} export, but your bank is set to {}. Change the bank in Settings to import it.",
                detected.label(),
                bank.label()
            );
        }
    }

    import_text(db, bank, &file_name, &text)
}

/// Upload history, newest first. The hand-made entries change one at a time, so
/// their count and period are read from the transactions; with none left, that
/// upload is not listed.
pub fn list(db: &Db) -> Result<Vec<ImportRecord>> {
    db.with(|conn| {
        let mut stmt = conn.prepare(
            "SELECT i.id, i.file_name, i.bank, i.imported_at, i.row_count,
                    CASE WHEN i.bank = ?1 THEN COUNT(t.id) ELSE i.new_count END,
                    i.duplicate_count,
                    CASE WHEN i.bank = ?1 THEN MIN(t.date) ELSE i.date_from END,
                    CASE WHEN i.bank = ?1 THEN MAX(t.date) ELSE i.date_to END
             FROM imports i
             LEFT JOIN import_rows r ON r.import_id = i.id AND i.bank = ?1
             LEFT JOIN transactions t ON t.id = r.transaction_id
             GROUP BY i.id
             HAVING i.bank <> ?1 OR COUNT(t.id) > 0
             ORDER BY i.id DESC",
        )?;
        let rows = stmt.query_map(params![manual::SOURCE], |row| {
            Ok(ImportRecord {
                id: row.get(0)?,
                file_name: row.get(1)?,
                bank: row.get(2)?,
                imported_at: row.get(3)?,
                row_count: row.get(4)?,
                new_count: row.get(5)?,
                duplicate_count: row.get(6)?,
                date_from: row.get(7)?,
                date_to: row.get(8)?,
            })
        })?;
        rows.collect()
    })
}

/// Gives an upload another name. Only the label changes, never its transactions.
pub fn rename(db: &Db, id: i64, name: &str) -> Result<()> {
    let name = collapse(name);
    if name.is_empty() || name.chars().count() > 120 {
        bail!("A file name needs 1 to 120 characters");
    }
    let changed = db.with(|conn| conn.execute("UPDATE imports SET file_name = ?1 WHERE id = ?2", params![name, id]))?;
    if changed == 0 {
        bail!("That upload no longer exists");
    }
    Ok(())
}

/// Removes an upload and the transactions only it contained. A transaction that
/// another upload also held (overlapping periods) stays, handed to that upload.
pub fn delete(db: &Db, id: i64) -> Result<()> {
    db.with(|conn| {
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE transactions
             SET import_id = (SELECT MIN(r.import_id) FROM import_rows r
                              WHERE r.transaction_id = transactions.id AND r.import_id <> ?1)
             WHERE import_id = ?1
               AND EXISTS (SELECT 1 FROM import_rows r
                           WHERE r.transaction_id = transactions.id AND r.import_id <> ?1)",
            params![id],
        )?;
        tx.execute("DELETE FROM imports WHERE id = ?1", params![id])?;
        tx.commit()
    })?;
    Ok(())
}
