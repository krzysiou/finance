use std::collections::HashMap;

use anyhow::Result;
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::storage::db::Db;

/// App preferences. `bank` stays empty until the first-run setup is done.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub bank: String,
    pub person_name: String,
    /// `system`, `en` or `pl`.
    pub language: String,
    pub sync_folder: String,
    /// The NAS the shared folder lives on, so the share can be mounted again when it is missing.
    pub sync_host: String,
    pub sidebar_hidden: bool,
    /// Overview charts whose category list is closed, for every month and view.
    pub expense_categories_hidden: bool,
    pub income_categories_hidden: bool,
    pub palette: String,
    pub font: String,
    pub density: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            bank: String::new(),
            person_name: String::new(),
            language: "system".into(),
            sync_folder: String::new(),
            sync_host: String::new(),
            sidebar_hidden: false,
            expense_categories_hidden: false,
            income_categories_hidden: false,
            palette: "emerald".into(),
            font: "inter".into(),
            density: "comfortable".into(),
        }
    }
}

impl Settings {
    fn sanitize(mut self) -> Self {
        if !["system", "light", "dark"].contains(&self.theme.as_str()) {
            self.theme = "system".into();
        }
        if !["", "pekao", "mbank"].contains(&self.bank.as_str()) {
            self.bank = String::new();
        }
        self.person_name = self.person_name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
        if !["system", "en", "pl"].contains(&self.language.as_str()) {
            self.language = "system".into();
        }
        self.sync_folder = self.sync_folder.trim().to_string();
        self.sync_host = clean_host(&self.sync_host);
        self.palette = choice(&self.palette, "emerald");
        self.font = choice(&self.font, "inter");
        if !["comfortable", "compact"].contains(&self.density.as_str()) {
            self.density = "comfortable".into();
        }
        self
    }
}

/// A host name or address. People paste `smb://nas.local/share` too, so the
/// scheme, user name and path are dropped. Anything odd becomes empty.
fn clean_host(value: &str) -> String {
    let value = value.trim();
    let value = value.split_once("://").map_or(value, |(_, rest)| rest);
    let value = value.split('/').next().unwrap_or_default();
    let value = value.rsplit_once('@').map_or(value, |(_, host)| host);
    let valid = !value.is_empty()
        && value.len() <= 253
        && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'));
    if valid {
        value.to_string()
    } else {
        String::new()
    }
}

/// A short identifier chosen in the UI, or `fallback` when it is empty or odd.
fn choice(value: &str, fallback: &str) -> String {
    let value = value.trim();
    let valid = !value.is_empty() && value.len() <= 40 && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if valid {
        value.to_string()
    } else {
        fallback.to_string()
    }
}

pub fn load(db: &Db) -> Result<Settings> {
    let stored: HashMap<String, String> = db.with(|conn| {
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    })?;
    let mut value = serde_json::to_value(Settings::default())?;
    if let Some(map) = value.as_object_mut() {
        for (key, raw) in stored {
            if let Ok(parsed) = serde_json::from_str(&raw) {
                map.insert(key, parsed);
            }
        }
    }
    Ok(serde_json::from_value::<Settings>(value).unwrap_or_default().sanitize())
}

pub fn save(db: &Db, settings: Settings) -> Result<Settings> {
    let settings = settings.sanitize();
    write(db, &settings)?;
    Ok(settings)
}

fn write(db: &Db, settings: &Settings) -> Result<()> {
    let value = serde_json::to_value(settings)?;
    db.with(|conn| {
        let tx = conn.transaction()?;
        if let Some(map) = value.as_object() {
            for (key, val) in map {
                tx.execute(
                    "INSERT INTO settings (key, value) VALUES (?1, ?2)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![key, val.to_string()],
                )?;
            }
        }
        tx.commit()
    })?;
    Ok(())
}
