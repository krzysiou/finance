use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use anyhow::{anyhow, Context, Result};
use rusqlite::Connection;

const MIGRATIONS: &[&str] = &[
    r#"
CREATE TABLE settings (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL
);

CREATE TABLE imports (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    file_name        TEXT NOT NULL,
    bank             TEXT NOT NULL,
    imported_at      TEXT NOT NULL,
    row_count        INTEGER NOT NULL,
    new_count        INTEGER NOT NULL,
    duplicate_count  INTEGER NOT NULL,
    date_from        TEXT,
    date_to          TEXT
);

CREATE TABLE transactions (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    import_id        INTEGER NOT NULL REFERENCES imports(id) ON DELETE CASCADE,
    fingerprint      TEXT NOT NULL UNIQUE,
    date             TEXT NOT NULL,
    amount_cents     INTEGER NOT NULL,
    description      TEXT NOT NULL,
    raw_description  TEXT NOT NULL,
    search_text      TEXT NOT NULL,
    category         TEXT NOT NULL,
    shared           INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX transactions_date ON transactions(date);
CREATE INDEX transactions_import ON transactions(import_id);

CREATE TABLE rules (
    key       TEXT PRIMARY KEY,
    category  TEXT NOT NULL
);

CREATE TABLE categories (
    name            TEXT PRIMARY KEY COLLATE NOCASE,
    kind            TEXT NOT NULL,
    builtin         INTEGER NOT NULL DEFAULT 0,
    position        INTEGER NOT NULL
);

INSERT INTO categories (name, kind, builtin, position) VALUES
    ('Żywność', 'expense', 1, 1),
    ('Restauracje i kawiarnie', 'expense', 1, 2),
    ('Mieszkanie', 'expense', 1, 3),
    ('Media i internet', 'expense', 1, 4),
    ('Transport', 'expense', 1, 5),
    ('Zdrowie', 'expense', 1, 6),
    ('Uroda i higiena', 'expense', 1, 7),
    ('Odzież', 'expense', 1, 8),
    ('Rozrywka', 'expense', 1, 9),
    ('Wakacje', 'expense', 1, 10),
    ('Dzieci', 'expense', 1, 11),
    ('Edukacja', 'expense', 1, 12),
    ('Prezenty i okazje', 'expense', 1, 13),
    ('Rachunki i opłaty', 'expense', 1, 14),
    ('Inne wydatki', 'expense', 1, 15),
    ('Wynagrodzenie', 'income', 1, 16),
    ('Inne wpływy', 'income', 1, 17),
    ('Przelewy własne', 'internal', 1, 18);
"#,
    // Which uploads contained which transactions. A transaction lives once, but
    // every upload that held it is linked, so overlapping files share rows safely.
    r#"
CREATE TABLE import_rows (
    import_id       INTEGER NOT NULL REFERENCES imports(id) ON DELETE CASCADE,
    transaction_id  INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    PRIMARY KEY (import_id, transaction_id)
);
CREATE INDEX import_rows_transaction ON import_rows(transaction_id);
INSERT INTO import_rows (import_id, transaction_id) SELECT import_id, id FROM transactions;
"#,
];

/// Shared handle to the SQLite database.
#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        let mut conn = Connection::open(path).with_context(|| format!("opening database {}", path.display()))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
        migrate(&mut conn)?;
        Ok(Self(Arc::new(Mutex::new(conn))))
    }

    /// Run a closure with exclusive access to the connection. Keep closures
    /// short and never hold the lock across an `.await`.
    pub fn with<T>(&self, f: impl FnOnce(&mut Connection) -> rusqlite::Result<T>) -> Result<T> {
        let mut conn = self.0.lock().map_err(|_| anyhow!("database lock poisoned"))?;
        Ok(f(&mut conn)?)
    }
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version.max(0) as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql).with_context(|| format!("running migration {}", index + 1))?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

/// Current time as an RFC 3339 string.
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// In-memory database with the full schema, used by the test suite.
pub fn open_in_memory() -> Db {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate(&mut conn).unwrap();
    Db(Arc::new(Mutex::new(conn)))
}
