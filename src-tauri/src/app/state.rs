use tauri::{AppHandle, Emitter};

use crate::storage::db::Db;

pub const LEDGER_CHANGED: &str = "ledger-changed";

pub struct AppState {
    pub db: Db,
}

/// Tells the UI that transactions changed so open screens reload.
pub fn notify(app: &AppHandle) {
    let _ = app.emit(LEDGER_CHANGED, ());
}
