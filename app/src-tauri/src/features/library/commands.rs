use std::sync::Arc;

use tauri::State;

use crate::features::library::models::{
    BackupResult, Book, BookUpdate, BulkBookUpdate, BulkPolishResult, ImportResult,
    LibraryResponse, PolishResult,
};
use crate::shared::epub::models::EpubHealthReport;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

#[tauri::command]
pub fn get_library(state: State<'_, AppState>) -> AppResult<LibraryResponse> {
    state.library.get_library()
}

#[tauri::command]
pub fn import_epubs(state: State<'_, AppState>, paths: Vec<String>) -> AppResult<ImportResult> {
    state.library.import_epubs(paths)
}

#[tauri::command]
pub fn import_from_calibre(
    state: State<'_, AppState>,
    calibre_dir: String,
) -> AppResult<ImportResult> {
    state.library.import_from_calibre(&calibre_dir)
}

#[tauri::command]
pub fn update_book(state: State<'_, AppState>, update: BookUpdate) -> AppResult<Book> {
    state.library.update_book(update)
}

#[tauri::command]
pub fn update_book_cover(
    state: State<'_, AppState>,
    id: String,
    image_path: String,
) -> AppResult<Book> {
    state.library.update_book_cover(&id, &image_path)
}

#[tauri::command]
pub fn delete_book(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.library.delete_book(&id)
}

#[tauri::command]
pub fn export_catalog_csv(state: State<'_, AppState>, dest_dir: String) -> AppResult<String> {
    state.library.export_catalog_csv(&dest_dir)
}

#[tauri::command]
pub fn backup_library(state: State<'_, AppState>, dest_dir: String) -> AppResult<BackupResult> {
    state.library.backup_library(&dest_dir)
}

#[tauri::command]
pub fn create_collection(state: State<'_, AppState>, name: String) -> AppResult<LibraryResponse> {
    state.library.create_collection(&name)
}

#[tauri::command]
pub fn delete_collection(state: State<'_, AppState>, name: String) -> AppResult<LibraryResponse> {
    state.library.delete_collection(&name)
}

#[tauri::command]
pub fn bulk_update_books(state: State<'_, AppState>, req: BulkBookUpdate) -> AppResult<usize> {
    state.library.bulk_update_books(req)
}

#[tauri::command]
pub fn bulk_delete_books(state: State<'_, AppState>, ids: Vec<String>) -> AppResult<usize> {
    state.library.bulk_delete_books(ids)
}

#[tauri::command]
pub fn check_book_epub_health(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<EpubHealthReport> {
    state.library.check_book_epub_health(&id)
}

#[tauri::command]
pub async fn apply_online_cover(
    state: State<'_, AppState>,
    id: String,
    cover_url: String,
) -> AppResult<Book> {
    let svc = Arc::clone(&state.library);
    tauri::async_runtime::spawn_blocking(move || svc.apply_online_cover(&id, &cover_url))
        .await
        .map_err(|e| AppError::Internal(format!("Cover download failed: {e}")))?
}

#[tauri::command]
pub async fn polish_book(state: State<'_, AppState>, id: String) -> AppResult<PolishResult> {
    let svc = Arc::clone(&state.library);
    tauri::async_runtime::spawn_blocking(move || svc.polish_book(&id))
        .await
        .map_err(|e| AppError::Internal(format!("Polish task failed: {e}")))?
}

#[tauri::command]
pub async fn bulk_polish_books(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> AppResult<BulkPolishResult> {
    let svc = Arc::clone(&state.library);
    tauri::async_runtime::spawn_blocking(move || svc.bulk_polish_books(ids))
        .await
        .map_err(|e| AppError::Internal(format!("Bulk polish task failed: {e}")))?
}

#[tauri::command]
pub async fn recount_book_words(state: State<'_, AppState>, id: String) -> AppResult<Book> {
    let svc = Arc::clone(&state.library);
    tauri::async_runtime::spawn_blocking(move || svc.recount_book_words(&id))
        .await
        .map_err(|e| AppError::Internal(format!("Word count task failed: {e}")))?
}

#[tauri::command]
pub async fn recount_all_words(state: State<'_, AppState>) -> AppResult<usize> {
    let svc = Arc::clone(&state.library);
    tauri::async_runtime::spawn_blocking(move || svc.recount_all_words())
        .await
        .map_err(|e| AppError::Internal(format!("Word count task failed: {e}")))?
}
