use tauri::State;

use crate::features::devices::models::DeviceKind;
use crate::features::highlights::models::{ExportResult, HighlightItem};
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

#[tauri::command]
pub fn get_kobo_highlights(
    state: State<'_, AppState>,
    mount_path: String,
) -> AppResult<Vec<HighlightItem>> {
    state.highlights.get_kobo_highlights(&mount_path)
}

#[tauri::command]
pub fn parse_kindle_clippings(
    state: State<'_, AppState>,
    clippings_path: String,
) -> AppResult<Vec<HighlightItem>> {
    state.highlights.parse_kindle_clippings(&clippings_path)
}

#[tauri::command]
pub fn export_highlights_list_markdown(
    state: State<'_, AppState>,
    items: Vec<HighlightItem>,
    output_dir: String,
) -> AppResult<ExportResult> {
    state
        .highlights
        .export_highlights_list_markdown(&items, &output_dir)
}

#[tauri::command]
pub fn export_highlights_markdown(
    state: State<'_, AppState>,
    mount_path: String,
    output_dir: String,
) -> AppResult<ExportResult> {
    state
        .highlights
        .export_highlights_markdown(&mount_path, &output_dir)
}

#[tauri::command]
pub fn get_device_highlights(
    state: State<'_, AppState>,
    kind: DeviceKind,
    mount_path: String,
) -> AppResult<Vec<HighlightItem>> {
    state
        .highlights
        .get_device_highlights(kind == DeviceKind::Kobo, &mount_path)
}
