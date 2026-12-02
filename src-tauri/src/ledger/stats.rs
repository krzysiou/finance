use std::collections::BTreeMap;

use anyhow::{bail, Result};
use rusqlite::params;
use serde::Serialize;

use crate::{ledger::categories::INTERNAL, storage::db::Db};

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotal {
    pub category: String,
    pub cents: i64,
    pub count: i64,
}

/// Totals of one month. Expenses are positive amounts.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MonthSummary {
    pub year: i32,
    pub month: u32,
    pub income_cents: i64,
    pub expense_cents: i64,
    pub balance_cents: i64,
    pub transaction_count: i64,
    /// Transfers between your own accounts in this month, counted or not.
    pub internal_count: i64,
    pub income: Vec<CategoryTotal>,
    pub expenses: Vec<CategoryTotal>,
}

/// First day of the month and of the next one, as `yyyy-mm-dd`.
pub fn month_bounds(year: i32, month: u32) -> Result<(String, String)> {
    if !(1..=12).contains(&month) || !(1900..=3000).contains(&year) {
        bail!("Invalid month");
    }
    let (next_year, next_month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    Ok((format!("{year:04}-{month:02}-01"), format!("{next_year:04}-{next_month:02}-01")))
}

fn ranked(totals: BTreeMap<String, (i64, i64)>) -> Vec<CategoryTotal> {
    let mut list: Vec<CategoryTotal> =
        totals.into_iter().map(|(category, (cents, count))| CategoryTotal { category, cents, count }).collect();
    list.sort_by(|a, b| b.cents.cmp(&a.cents).then_with(|| a.category.cmp(&b.category)));
    list
}

/// Groups `(signed amount, category)` pairs of one month into category totals.
/// Internal transfers are left out unless `include_internal` is set.
pub fn summarize(year: i32, month: u32, entries: &[(i64, String)], include_internal: bool) -> MonthSummary {
    let mut income: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut expenses: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut transaction_count = 0;
    let internal_count = entries.iter().filter(|(_, category)| category == INTERNAL).count() as i64;

    for (amount, category) in entries.iter().filter(|(_, category)| include_internal || category != INTERNAL) {
        let bucket = if *amount < 0 { &mut expenses } else { &mut income };
        let entry = bucket.entry(category.clone()).or_insert((0, 0));
        entry.0 += amount.abs();
        entry.1 += 1;
        transaction_count += 1;
    }

    let income_cents = income.values().map(|(cents, _)| cents).sum();
    let expense_cents = expenses.values().map(|(cents, _)| cents).sum();
    MonthSummary {
        year,
        month,
        income_cents,
        expense_cents,
        balance_cents: income_cents - expense_cents,
        transaction_count,
        internal_count,
        income: ranked(income),
        expenses: ranked(expenses),
    }
}

/// Summary of one month of the local ledger: everything of yours, which
/// includes what you shared.
pub fn month_summary(db: &Db, year: i32, month: u32, include_internal: bool) -> Result<MonthSummary> {
    let (start, end) = month_bounds(year, month)?;
    let entries = db.with(|conn| {
        let mut stmt =
            conn.prepare("SELECT amount_cents, category FROM transactions WHERE date >= ?1 AND date < ?2")?;
        let rows = stmt.query_map(params![start, end], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<(i64, String)>>>()
    })?;
    Ok(summarize(year, month, &entries, include_internal))
}

/// Months that have transactions, newest first, as `yyyy-mm`.
pub fn available_months(db: &Db) -> Result<Vec<String>> {
    db.with(|conn| {
        let mut stmt =
            conn.prepare("SELECT DISTINCT substr(date, 1, 7) AS month FROM transactions ORDER BY month DESC")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        rows.collect()
    })
}
