use anyhow::{anyhow, bail, Result};
use rusqlite::{params, params_from_iter, types::Value, Connection, Row};
use serde::{Deserialize, Serialize};

use crate::{
    import::clean::{collapse, normalize, rule_key},
    ledger::{categories, rules},
    storage::db::Db,
};

const DEFAULT_PAGE: i64 = 100;
const MAX_PAGE: i64 = 500;

const SELECT: &str = "SELECT t.id, t.import_id, COALESCE(i.file_name, ''), t.date, t.amount_cents, t.description,
        t.raw_description, t.category, t.shared, COALESCE(i.bank = 'manual', 0)
    FROM transactions t LEFT JOIN imports i ON i.id = t.import_id";

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: i64,
    pub import_id: i64,
    pub file_name: String,
    /// Typed in by hand rather than read from a file.
    pub manual: bool,
    pub date: String,
    pub amount_cents: i64,
    pub description: String,
    pub raw_description: String,
    pub category: String,
    /// Only ever set by hand: new transactions start out personal.
    pub shared: bool,
    /// Who shared it, for a transaction that belongs to somebody else. Empty
    /// for your own.
    pub person: Option<String>,
}

/// Which transactions to list or export. Dates are `yyyy-mm-dd`, inclusive.
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct TransactionFilter {
    pub from: Option<String>,
    pub to: Option<String>,
    /// `expense` or `income`.
    pub kind: Option<String>,
    pub category: Option<String>,
    pub search: Option<String>,
    pub import_id: Option<i64>,
    pub shared: Option<bool>,
    /// Also list what other people shared with you (read from the shared folder).
    pub include_others: Option<bool>,
    /// With `include_others`: only this person's shared transactions.
    pub person: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransactionPage {
    pub items: Vec<Transaction>,
    pub total: i64,
    pub income_cents: i64,
    pub expense_cents: i64,
    /// Set when the others' transactions could not be read.
    pub warning: Option<String>,
    /// Everyone who shares, when the others' transactions were asked for.
    pub people: Vec<String>,
}

#[derive(Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct TransactionPatch {
    pub description: Option<String>,
    pub category: Option<String>,
    pub shared: Option<bool>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateResult {
    pub transaction: Transaction,
    pub similar_updated: usize,
}

fn read(row: &Row) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: row.get(0)?,
        import_id: row.get(1)?,
        file_name: row.get(2)?,
        manual: row.get::<_, i64>(9)? != 0,
        date: row.get(3)?,
        amount_cents: row.get(4)?,
        description: row.get(5)?,
        raw_description: row.get(6)?,
        category: row.get(7)?,
        shared: row.get::<_, i64>(8)? != 0,
        person: None,
    })
}

fn where_clause(filter: &TransactionFilter) -> (String, Vec<Value>) {
    let mut parts: Vec<String> = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    if let Some(from) = &filter.from {
        parts.push("t.date >= ?".into());
        values.push(Value::Text(from.clone()));
    }
    if let Some(to) = &filter.to {
        parts.push("t.date <= ?".into());
        values.push(Value::Text(to.clone()));
    }
    match filter.kind.as_deref() {
        Some("expense") => parts.push("t.amount_cents < 0".into()),
        Some("income") => parts.push("t.amount_cents >= 0".into()),
        _ => {}
    }
    if let Some(category) = filter.category.as_ref().filter(|value| !value.is_empty()) {
        parts.push("t.category = ?".into());
        values.push(Value::Text(category.clone()));
    }
    if let Some(import_id) = filter.import_id {
        parts.push("t.id IN (SELECT transaction_id FROM import_rows WHERE import_id = ?)".into());
        values.push(Value::Integer(import_id));
    }
    if let Some(shared) = filter.shared {
        parts.push("t.shared = ?".into());
        values.push(Value::Integer(i64::from(shared)));
    }
    if let Some(search) = &filter.search {
        for token in normalize(search).split(' ').filter(|token| !token.is_empty()) {
            parts.push("t.search_text LIKE ?".into());
            values.push(Value::Text(format!("%{token}%")));
        }
    }

    let clause = if parts.is_empty() { String::new() } else { format!(" WHERE {}", parts.join(" AND ")) };
    (clause, values)
}

/// Page size and start of a filter, within the allowed bounds.
pub fn page_bounds(filter: &TransactionFilter) -> (i64, i64) {
    (filter.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE), filter.offset.unwrap_or(0).max(0))
}

/// One page of transactions, newest first, with totals for the whole filter.
pub fn list(db: &Db, filter: &TransactionFilter) -> Result<TransactionPage> {
    let (clause, values) = where_clause(filter);
    let (limit, offset) = page_bounds(filter);

    db.with(|conn| {
        let (total, income_cents, expense_cents) = conn.query_row(
            &format!(
                "SELECT COUNT(*),
                    COALESCE(SUM(CASE WHEN t.amount_cents > 0 THEN t.amount_cents END), 0),
                    COALESCE(SUM(CASE WHEN t.amount_cents < 0 THEN -t.amount_cents END), 0)
                 FROM transactions t{clause}"
            ),
            params_from_iter(values.iter()),
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

        let mut all = values.clone();
        all.push(Value::Integer(limit));
        all.push(Value::Integer(offset));
        let mut stmt = conn.prepare(&format!("{SELECT}{clause} ORDER BY t.date DESC, t.id DESC LIMIT ? OFFSET ?"))?;
        let items = stmt.query_map(params_from_iter(all.iter()), read)?.collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(TransactionPage { items, total, income_cents, expense_cents, warning: None, people: Vec::new() })
    })
}

/// Every matching transaction, oldest first. Used for exports.
pub fn list_all(db: &Db, filter: &TransactionFilter) -> Result<Vec<Transaction>> {
    let (clause, values) = where_clause(filter);
    db.with(|conn| {
        let mut stmt = conn.prepare(&format!("{SELECT}{clause} ORDER BY t.date ASC, t.id ASC"))?;
        let rows = stmt.query_map(params_from_iter(values.iter()), read)?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    })
}

fn fetch(conn: &Connection, id: i64) -> rusqlite::Result<Option<Transaction>> {
    let mut stmt = conn.prepare(&format!("{SELECT} WHERE t.id = ?1"))?;
    let mut rows = stmt.query_map(params![id], read)?;
    rows.next().transpose()
}

pub fn get(db: &Db, id: i64) -> Result<Transaction> {
    db.with(|conn| fetch(conn, id))?.ok_or_else(|| anyhow!("Transaction not found"))
}

/// Applies a patch. With `remember`, a changed category also becomes the rule
/// for every transaction with a similar description, past and future. Sharing
/// is never copied to other transactions.
pub fn update(db: &Db, id: i64, patch: &TransactionPatch, remember: bool) -> Result<UpdateResult> {
    let current = get(db, id)?;

    let description = match &patch.description {
        Some(text) => {
            let text = collapse(text);
            if text.is_empty() {
                bail!("The description cannot be empty");
            }
            text
        }
        None => current.description.clone(),
    };
    let category = patch.category.clone().unwrap_or_else(|| current.category.clone());
    if !db.with(|conn| categories::is_valid(conn, current.amount_cents, &category))? {
        bail!("\"{category}\" is not a category for this kind of transaction");
    }

    let search_text = normalize(&format!("{description} {}", current.raw_description));
    let key = rule_key(&current.raw_description);
    let remember = remember && patch.category.is_some() && !key.is_empty();

    let similar_updated = db.with(|conn| {
        let tx = conn.transaction()?;
        let shared = patch.shared.unwrap_or(current.shared);
        tx.execute(
            "UPDATE transactions SET description = ?1, category = ?2, shared = ?3, search_text = ?4 WHERE id = ?5",
            params![description, category, i64::from(shared), search_text, id],
        )?;

        let mut updated = 0;
        if remember {
            rules::upsert(&tx, &key, &rules::Rule { category: category.clone() })?;
            let others: Vec<(i64, String, i64)> = {
                let mut stmt =
                    tx.prepare("SELECT id, raw_description, amount_cents FROM transactions WHERE id != ?1")?;
                let rows = stmt.query_map(params![id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
                rows.collect::<rusqlite::Result<_>>()?
            };
            for (other_id, raw, amount) in others {
                if rule_key(&raw) != key || !categories::is_valid(&tx, amount, &category)? {
                    continue;
                }
                tx.execute("UPDATE transactions SET category = ?1 WHERE id = ?2", params![category, other_id])?;
                updated += 1;
            }
        }
        tx.commit()?;
        Ok(updated)
    })?;

    Ok(UpdateResult { transaction: get(db, id)?, similar_updated })
}

pub fn delete(db: &Db, id: i64) -> Result<()> {
    db.with(|conn| conn.execute("DELETE FROM transactions WHERE id = ?1", params![id]))?;
    Ok(())
}
