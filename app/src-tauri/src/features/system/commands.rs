use std::sync::Arc;

use tauri::State;

use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

#[tauri::command]
pub async fn pick_files(
    state: State<'_, AppState>,
    title: String,
    filter_name: String,
    extensions: Vec<String>,
    multiple: bool,
) -> AppResult<Vec<String>> {
    let svc = Arc::clone(&state.system);
    tauri::async_runtime::spawn_blocking(move || {
        svc.pick_files(title, filter_name, extensions, multiple)
    })
    .await
    .map_err(|e| AppError::Internal(format!("Picker task failed: {e}")))?
}

#[tauri::command]
pub async fn pick_folder(
    state: State<'_, AppState>,
    title: String,
    default_dir: Option<String>,
) -> AppResult<Option<String>> {
    let svc = Arc::clone(&state.system);
    tauri::async_runtime::spawn_blocking(move || svc.pick_folder(title, default_dir))
        .await
        .map_err(|e| AppError::Internal(format!("Picker task failed: {e}")))?
}

#[tauri::command]
pub fn open_folder(state: State<'_, AppState>, path: String) -> AppResult<()> {
    state.system.open_folder(path)
}
