use std::path::Path;

use anyhow::{Context, Result};

use crate::{
    ledger::{
        sheet::{self, SheetRow},
        transactions::{self, Transaction, TransactionFilter},
    },
    storage::db::Db,
};

/// Spreadsheet rows for transactions, attributed to `person` unless they
/// belong to somebody else.
pub fn to_rows(transactions: &[Transaction], person: &str) -> Vec<SheetRow> {
    transactions
        .iter()
        .map(|item| SheetRow {
            date: item.date.clone(),
            amount_cents: item.amount_cents,
            category: item.category.clone(),
            person: item.person.clone().unwrap_or_else(|| person.to_string()),
            shared: item.shared,
            description: item.description.clone(),
        })
        .collect()
}

/// Writes the transactions matching `filter` to `destination` in the shared
/// spreadsheet's format, always with the column names, and returns how many were written.
pub fn export_to_file(db: &Db, filter: &TransactionFilter, person: &str, destination: &Path) -> Result<usize> {
    write_items(&transactions::list_all(db, filter)?, person, destination)
}

/// Writes these transactions (oldest first) to `destination` as the sheet CSV.
pub fn write_items(items: &[Transaction], person: &str, destination: &Path) -> Result<usize> {
    let csv = sheet::to_csv(&to_rows(items, person), true);
    std::fs::write(destination, csv).with_context(|| format!("Could not write {}", destination.display()))?;
    Ok(items.len())
}
