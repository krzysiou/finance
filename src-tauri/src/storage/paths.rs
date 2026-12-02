use std::path::PathBuf;

use anyhow::{Context, Result};

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Root of everything Finance stores: `~/.finance`.
/// `FINANCE_HOME` overrides it (useful for development and tests).
pub fn data_dir() -> PathBuf {
    match std::env::var_os("FINANCE_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => home_dir().join(".finance"),
    }
}

pub fn database_path() -> PathBuf {
    data_dir().join("finance.db")
}

pub fn ensure_data_dir() -> Result<PathBuf> {
    let root = data_dir();
    std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
    Ok(root)
}
