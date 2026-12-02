use std::path::PathBuf;

use anyhow::anyhow;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{
    app::{
        error::CmdResult,
        state::{notify, AppState},
    },
    commands::share::blocking,
    import::Bank,
    ledger::{
        categories::{self, Category},
        export,
        imports::{self, ImportRecord, ImportReport},
        manual::{self, NewTransaction},
        stats::{self, MonthSummary},
        transactions::{self, TransactionFilter, TransactionPage, TransactionPatch, UpdateResult},
    },
    share::{self, others, volume::SystemVolumes},
    storage::settings,
};

/// Result of importing one file of a batch.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOutcome {
    pub file_name: String,
    pub report: Option<ImportReport>,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn list_categories(state: State<'_, AppState>) -> CmdResult<Vec<Category>> {
    Ok(categories::list(&state.db)?)
}

/// Imports statement files for the bank chosen in Settings. Every file gets its
/// own outcome, so one bad file does not stop the others.
#[tauri::command]
pub async fn import_files(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> CmdResult<Vec<ImportOutcome>> {
    let settings = settings::load(&state.db)?;
    let bank = Bank::from_id(&settings.bank).ok_or_else(|| anyhow!("Choose your bank in Settings first"))?;

    let outcomes = paths
        .into_iter()
        .map(|path| {
            let path = PathBuf::from(path);
            let file_name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            match imports::import_file(&state.db, bank, &path) {
                Ok(report) => ImportOutcome { file_name, report: Some(report), error: None },
                Err(error) => ImportOutcome { file_name, report: None, error: Some(format!("{error:#}")) },
            }
        })
        .collect();

    notify(&app);
    Ok(outcomes)
}

#[tauri::command]
pub async fn list_imports(state: State<'_, AppState>) -> CmdResult<Vec<ImportRecord>> {
    Ok(imports::list(&state.db)?)
}

#[tauri::command]
pub async fn rename_import(app: AppHandle, state: State<'_, AppState>, id: i64, name: String) -> CmdResult<()> {
    imports::rename(&state.db, id, &name)?;
    notify(&app);
    Ok(())
}

#[tauri::command]
pub async fn delete_import(app: AppHandle, state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    imports::delete(&state.db, id)?;
    notify(&app);
    Ok(())
}

#[tauri::command]
pub async fn list_transactions(state: State<'_, AppState>, filter: TransactionFilter) -> CmdResult<TransactionPage> {
    let settings = settings::load(&state.db)?;
    if !others::wants_others(&filter, &settings) {
        return Ok(transactions::list(&state.db, &filter)?);
    }
    let db = state.db.clone();
    blocking(move || {
        let found = collect_with_others(&db, &settings, &filter)?;
        Ok(others::page(&found.items, &filter, found.warning, found.people))
    })
    .await
}

/// Yours and, when asked for, the others' transactions, newest first. The
/// shared folder is read off the async runtime: it may be a slow network share.
fn collect_with_others(
    db: &crate::storage::db::Db,
    settings: &settings::Settings,
    filter: &TransactionFilter,
) -> anyhow::Result<others::Collected> {
    others::collect(db, settings, filter, || {
        let store = share::open_store(settings, &SystemVolumes)?;
        share::load_rows(&store)
    })
}

#[tauri::command]
pub async fn add_transaction(app: AppHandle, state: State<'_, AppState>, entry: NewTransaction) -> CmdResult<i64> {
    let id = manual::add(&state.db, &entry)?;
    notify(&app);
    Ok(id)
}

#[tauri::command]
pub async fn update_transaction(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    patch: TransactionPatch,
    remember: bool,
) -> CmdResult<UpdateResult> {
    let result = transactions::update(&state.db, id, &patch, remember)?;
    notify(&app);
    Ok(result)
}

#[tauri::command]
pub async fn delete_transaction(app: AppHandle, state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    transactions::delete(&state.db, id)?;
    notify(&app);
    Ok(())
}

#[tauri::command]
pub async fn month_summary(
    state: State<'_, AppState>,
    year: i32,
    month: u32,
    include_internal: bool,
) -> CmdResult<MonthSummary> {
    Ok(stats::month_summary(&state.db, year, month, include_internal)?)
}

#[tauri::command]
pub async fn available_months(state: State<'_, AppState>) -> CmdResult<Vec<String>> {
    Ok(stats::available_months(&state.db)?)
}

/// Writes the transactions matching `filter` to a CSV for the shared spreadsheet.
#[tauri::command]
pub async fn export_transactions(
    state: State<'_, AppState>,
    filter: TransactionFilter,
    destination: String,
) -> CmdResult<usize> {
    let settings = settings::load(&state.db)?;
    let db = state.db.clone();
    blocking(move || {
        let mut found = collect_with_others(&db, &settings, &filter)?;
        found.items.reverse();
        export::write_items(&found.items, &settings.person_name, &PathBuf::from(destination))
    })
    .await
}
