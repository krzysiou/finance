use rusqlite::{params, Connection, OptionalExtension};

/// What to do with transactions whose description matches a key. Sharing is
/// never part of a rule: every transaction is shared by hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub category: String,
}

/// The rule remembered for a description key, if any.
pub fn lookup(conn: &Connection, key: &str) -> rusqlite::Result<Option<Rule>> {
    conn.query_row("SELECT category FROM rules WHERE key = ?1", params![key], |row| Ok(Rule { category: row.get(0)? }))
        .optional()
}

/// Remembers a rule for every future transaction with this key.
pub fn upsert(conn: &Connection, key: &str, rule: &Rule) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO rules (key, category) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET category = excluded.category",
        params![key, rule.category],
    )?;
    Ok(())
}
