use tauri::State;

use crate::{
    app::{error::CmdResult, state::AppState},
    share::{self, view::SharedMonth, volume::SystemVolumes, SyncReport},
    storage::settings,
};

/// Runs a blocking closure off the async runtime: the shared location is
/// usually a network share or a remote server and may be slow or unreachable.
pub async fn blocking<T: Send + 'static>(task: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> CmdResult<T> {
    let result = tauri::async_runtime::spawn_blocking(task).await.map_err(|error| anyhow::anyhow!("{error}"))?;
    Ok(result?)
}

/// Publishes this person's shared transactions and refreshes the merged file.
#[tauri::command]
/// A `background` sync never mounts the share.
pub async fn sync_now(state: State<'_, AppState>, background: bool) -> CmdResult<SyncReport> {
    let db = state.db.clone();
    let settings = settings::load(&db)?;
    blocking(move || {
        let store = if background {
            share::open_ready_store(&settings, &SystemVolumes)?
        } else {
            share::open_store(&settings, &SystemVolumes)?
        };
        share::sync(&db, &settings.person_name, &store)
    })
    .await
}

/// Months with shared transactions, read from the shared location.
#[tauri::command]
pub async fn shared_months(state: State<'_, AppState>) -> CmdResult<Vec<String>> {
    let settings = settings::load(&state.db)?;
    blocking(move || {
        let store = share::open_store(&settings, &SystemVolumes)?;
        Ok(share::view::months(&share::load_rows(&store)?))
    })
    .await
}

/// The shared month overview, read from the shared location.
#[tauri::command]
pub async fn shared_month(
    state: State<'_, AppState>,
    year: i32,
    month: u32,
    include_internal: bool,
) -> CmdResult<SharedMonth> {
    let settings = settings::load(&state.db)?;
    blocking(move || {
        let store = share::open_store(&settings, &SystemVolumes)?;
        share::view::month_view(&share::load_rows(&store)?, year, month, include_internal)
    })
    .await
}
