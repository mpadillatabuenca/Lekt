use std::sync::Arc;

use tauri::State;

use crate::features::devices::models::{
    DbBackupItem, DeviceInfo, DeviceKind, DeviceOnlyBook, DeviceSyncResult, KoboDeviceInfo,
    KoboHealthReport, RepairResult, RestoreResult, SyncResult,
};
use crate::features::library::models::ImportResult;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

#[tauri::command]
pub fn detect_kobo(state: State<'_, AppState>) -> AppResult<Option<KoboDeviceInfo>> {
    state.devices.detect_kobo()
}

#[tauri::command]
pub fn list_kobo_db_backups(state: State<'_, AppState>) -> AppResult<Vec<DbBackupItem>> {
    state.devices.list_kobo_db_backups()
}

#[tauri::command]
pub fn get_kobo_db_backups_dir(state: State<'_, AppState>) -> AppResult<String> {
    state.devices.get_kobo_db_backups_dir()
}

#[tauri::command]
pub fn check_kobo_health(
    state: State<'_, AppState>,
    mount_path: String,
) -> AppResult<KoboHealthReport> {
    state.devices.check_kobo_health(&mount_path)
}

#[tauri::command]
pub fn backup_kobo_db(state: State<'_, AppState>, mount_path: String) -> AppResult<String> {
    state.devices.backup_kobo_db(&mount_path)
}

#[tauri::command]
pub fn repair_kobo_db(state: State<'_, AppState>, mount_path: String) -> AppResult<RepairResult> {
    state.devices.repair_kobo_db(&mount_path)
}

#[tauri::command]
pub fn send_book_to_kobo(
    state: State<'_, AppState>,
    mount_path: String,
    book_id: String,
) -> AppResult<String> {
    state.devices.send_book_to_kobo(&mount_path, &book_id)
}

#[tauri::command]
pub fn sync_kobo(state: State<'_, AppState>, mount_path: String) -> AppResult<SyncResult> {
    state.devices.sync_kobo(&mount_path)
}

#[tauri::command]
pub fn restore_progress_to_kobo(
    state: State<'_, AppState>,
    mount_path: String,
) -> AppResult<RestoreResult> {
    state.devices.restore_progress_to_kobo(&mount_path)
}

#[tauri::command]
pub fn detect_devices(state: State<'_, AppState>) -> AppResult<Vec<DeviceInfo>> {
    state.devices.detect_devices()
}

#[tauri::command]
pub fn add_saved_device(
    state: State<'_, AppState>,
    name: String,
    kind: DeviceKind,
    path: String,
) -> AppResult<Vec<DeviceInfo>> {
    state.devices.add_saved_device(name, kind, path)
}

#[tauri::command]
pub fn remove_saved_device(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Vec<DeviceInfo>> {
    state.devices.remove_saved_device(id)
}

#[tauri::command]
pub fn sync_device(
    state: State<'_, AppState>,
    device_id: String,
    kind: DeviceKind,
    mount_path: String,
) -> AppResult<DeviceSyncResult> {
    state.devices.sync_device(&device_id, kind, &mount_path)
}

#[tauri::command]
pub fn send_book_to_device(
    state: State<'_, AppState>,
    kind: DeviceKind,
    mount_path: String,
    book_id: String,
) -> AppResult<String> {
    state.devices.send_book_to_device(kind, &mount_path, &book_id)
}

#[tauri::command]
pub async fn eject_device(state: State<'_, AppState>, mount_path: String) -> AppResult<()> {
    let svc = Arc::clone(&state.devices);
    tauri::async_runtime::spawn_blocking(move || svc.eject_device(&mount_path))
        .await
        .map_err(|e| AppError::Internal(format!("Eject task failed: {e}")))?
}

#[tauri::command]
pub fn scan_device_only_books(
    state: State<'_, AppState>,
    kind: DeviceKind,
    mount_path: String,
) -> AppResult<Vec<DeviceOnlyBook>> {
    state.devices.scan_device_only_books(kind, &mount_path)
}

#[tauri::command]
pub fn import_books_from_device(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> AppResult<ImportResult> {
    state.devices.import_books_from_device(paths)
}
