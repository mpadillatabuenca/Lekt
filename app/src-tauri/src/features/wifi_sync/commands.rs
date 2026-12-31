use tauri::State;

use crate::features::wifi_sync::models::WifiServerStatus;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

#[tauri::command]
pub fn start_wifi_server(state: State<'_, AppState>, port: u16) -> AppResult<WifiServerStatus> {
    state.wifi_sync.start(port)
}

#[tauri::command]
pub fn stop_wifi_server(state: State<'_, AppState>) -> AppResult<WifiServerStatus> {
    state.wifi_sync.stop()
}

#[tauri::command]
pub fn get_wifi_server_status(state: State<'_, AppState>) -> AppResult<WifiServerStatus> {
    state.wifi_sync.status()
}
