use std::sync::Arc;

use tauri::State;

use crate::features::metadata::models::OnlineMetadataCandidate;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

#[tauri::command]
pub async fn search_online_metadata(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<Vec<OnlineMetadataCandidate>> {
    let svc = Arc::clone(&state.metadata);
    tauri::async_runtime::spawn_blocking(move || svc.search_online_metadata(&query))
        .await
        .map_err(|e| AppError::Internal(format!("Metadata search failed: {e}")))?
}
