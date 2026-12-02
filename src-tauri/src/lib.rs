mod app;
mod commands;
pub mod import;
pub mod ledger;
pub mod share;
pub mod storage;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            storage::paths::ensure_data_dir()?;
            let db = storage::db::Db::open(&storage::paths::database_path())?;
            app.manage(app::state::AppState { db });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::app_info,
            commands::system::get_settings,
            commands::system::save_settings,
            commands::system::reveal_data_dir,
            commands::ledger::list_categories,
            commands::ledger::import_files,
            commands::ledger::list_imports,
            commands::ledger::rename_import,
            commands::ledger::delete_import,
            commands::ledger::list_transactions,
            commands::ledger::add_transaction,
            commands::ledger::update_transaction,
            commands::ledger::delete_transaction,
            commands::ledger::month_summary,
            commands::ledger::available_months,
            commands::ledger::export_transactions,
            commands::share::sync_now,
            commands::share::shared_months,
            commands::share::shared_month,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Finance");
}
