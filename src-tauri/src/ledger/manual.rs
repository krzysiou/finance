//! Transactions typed in by hand. They live under one upload of their own, so
//! they are listed, exported, shared and removed like any other.

use anyhow::{bail, Result};
use chrono::NaiveDate;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;

use crate::{
    import::clean::{collapse, normalize},
    ledger::categories,
    storage::db::{now, Db},
};

/// `bank` of the upload that holds hand-made transactions.
pub const SOURCE: &str = "manual";

const MAX_DESCRIPTION: usize = 200;
/// A hundred million złoty: anything above is a typing mistake.
const MAX_CENTS: u64 = 10_000_000_000;

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NewTransaction {
    /// `yyyy-mm-dd`.
    pub date: String,
    /// Negative for expenses.
    pub amount_cents: i64,
    pub description: String,
    pub category: String,
    pub shared: bool,
}

/// Adds one transaction. Two identical entries are two transactions: what is
/// typed in is never dropped as a duplicate.
pub fn add(db: &Db, entry: &NewTransaction) -> Result<i64> {
    let valid_date = NaiveDate::parse_from_str(&entry.date, "%Y-%m-%d")
        .is_ok_and(|date| date.format("%Y-%m-%d").to_string() == entry.date)
        && entry.date.as_str() >= "1900";
    if !valid_date {
        bail!("Enter a valid date");
    }
    if entry.amount_cents == 0 || entry.amount_cents.unsigned_abs() > MAX_CENTS {
        bail!("Enter an amount above zero");
    }
    let description = collapse(&entry.description);
    if description.is_empty() || description.chars().count() > MAX_DESCRIPTION {
        bail!("A description needs 1 to {MAX_DESCRIPTION} characters");
    }
    if !db.with(|conn| categories::is_valid(conn, entry.amount_cents, &entry.category))? {
        bail!("\"{}\" is not a category for this kind of transaction", entry.category);
    }

    db.with(|conn| {
        let tx = conn.transaction()?;
        let existing: Option<i64> = tx
            .query_row("SELECT id FROM imports WHERE bank = ?1 ORDER BY id LIMIT 1", params![SOURCE], |row| row.get(0))
            .optional()?;
        let import_id = match existing {
            Some(id) => id,
            None => {
                // No file name: the interface names this upload in its own language.
                tx.execute(
                    "INSERT INTO imports (file_name, bank, imported_at, row_count, new_count, duplicate_count)
                     VALUES ('', ?1, ?2, 0, 0, 0)",
                    params![SOURCE, now()],
                )?;
                tx.last_insert_rowid()
            }
        };

        tx.execute(
            "INSERT INTO transactions
                (import_id, fingerprint, date, amount_cents, description, raw_description, search_text, category, shared)
             VALUES (?1, 'manual|' || lower(hex(randomblob(16))), ?2, ?3, ?4, ?4, ?5, ?6, ?7)",
            params![
                import_id,
                entry.date,
                entry.amount_cents,
                description,
                normalize(&description),
                entry.category,
                i64::from(entry.shared)
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute("INSERT INTO import_rows (import_id, transaction_id) VALUES (?1, ?2)", params![import_id, id])?;
        tx.execute("UPDATE imports SET imported_at = ?1 WHERE id = ?2", params![now(), import_id])?;
        tx.commit()?;
        Ok(id)
    })
}
