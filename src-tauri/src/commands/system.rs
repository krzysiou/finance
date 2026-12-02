use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{
    app::{error::CmdResult, state::AppState},
    storage::{
        paths,
        settings::{self, Settings},
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub database_path: String,
}

#[tauri::command]
pub async fn app_info(app: AppHandle) -> CmdResult<AppInfo> {
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: paths::data_dir().to_string_lossy().into_owned(),
        database_path: paths::database_path().to_string_lossy().into_owned(),
    })
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> CmdResult<Settings> {
    Ok(settings::load(&state.db)?)
}

#[tauri::command]
pub async fn save_settings(state: State<'_, AppState>, settings: Settings) -> CmdResult<Settings> {
    Ok(settings::save(&state.db, settings)?)
}

/// Opens the data folder in Finder.
#[tauri::command]
pub async fn reveal_data_dir() -> CmdResult<()> {
    std::process::Command::new("/usr/bin/open").arg(paths::data_dir()).status()?;
    Ok(())
}
