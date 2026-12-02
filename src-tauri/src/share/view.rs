use std::collections::BTreeMap;

use anyhow::Result;
use serde::Serialize;

use crate::ledger::{
    categories::INTERNAL,
    sheet::SheetRow,
    stats::{month_bounds, summarize, MonthSummary},
};

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PersonTotal {
    pub person: String,
    pub income_cents: i64,
    pub expense_cents: i64,
    pub count: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SharedTransaction {
    pub date: String,
    pub person: String,
    pub category: String,
    pub description: String,
    pub amount_cents: i64,
}

/// `from` owes `to` this much to make shared expenses equal.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Settlement {
    pub from: String,
    pub to: String,
    pub cents: i64,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SharedMonth {
    pub summary: MonthSummary,
    pub people: Vec<PersonTotal>,
    pub settlement: Option<Settlement>,
    pub transactions: Vec<SharedTransaction>,
}

/// Months that have shared transactions, newest first, as `yyyy-mm`.
pub fn months(rows: &[SheetRow]) -> Vec<String> {
    let mut months: Vec<String> = rows.iter().filter(|row| row.shared).map(|row| row.date[..7].to_string()).collect();
    months.sort_unstable_by(|a, b| b.cmp(a));
    months.dedup();
    months
}

/// With exactly two people, what one owes the other for equal shares of the
/// shared expenses.
pub fn settle(people: &[PersonTotal]) -> Option<Settlement> {
    let [first, second] = people else {
        return None;
    };
    let difference = first.expense_cents - second.expense_cents;
    let cents = difference.abs() / 2;
    if cents == 0 {
        return None;
    }
    let (payer, other) = if difference > 0 { (first, second) } else { (second, first) };
    Some(Settlement { from: other.person.clone(), to: payer.person.clone(), cents })
}

/// Everything the shared screen shows for one month.
pub fn month_view(rows: &[SheetRow], year: i32, month: u32, include_internal: bool) -> Result<SharedMonth> {
    let (start, end) = month_bounds(year, month)?;
    let shared: Vec<&SheetRow> = rows.iter().filter(|row| row.shared).collect();
    let in_month: Vec<&SheetRow> = shared
        .iter()
        .copied()
        .filter(|row| row.date >= start && row.date < end && (include_internal || row.category != INTERNAL))
        .collect();

    let entries: Vec<(i64, String)> = in_month.iter().map(|row| (row.amount_cents, row.category.clone())).collect();
    let summary = summarize(year, month, &entries, include_internal);

    let mut totals: BTreeMap<String, PersonTotal> = shared
        .iter()
        .map(|row| {
            (
                row.person.clone(),
                PersonTotal { person: row.person.clone(), income_cents: 0, expense_cents: 0, count: 0 },
            )
        })
        .collect();
    for row in &in_month {
        if let Some(total) = totals.get_mut(&row.person) {
            total.count += 1;
            if row.amount_cents < 0 {
                total.expense_cents -= row.amount_cents;
            } else {
                total.income_cents += row.amount_cents;
            }
        }
    }
    let people: Vec<PersonTotal> = totals.into_values().collect();

    let mut transactions: Vec<SharedTransaction> = in_month
        .iter()
        .map(|row| SharedTransaction {
            date: row.date.clone(),
            person: row.person.clone(),
            category: row.category.clone(),
            description: row.description.clone(),
            amount_cents: row.amount_cents,
        })
        .collect();
    transactions.sort_by(|a, b| b.date.cmp(&a.date));

    Ok(SharedMonth { summary, settlement: settle(&people), people, transactions })
}
