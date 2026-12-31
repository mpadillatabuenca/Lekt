use tauri::State;

use crate::features::library::models::LibraryResponse;
use crate::features::profiles::models::ProfilesResponse;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> AppResult<ProfilesResponse> {
    state.profiles.list_profiles()
}

#[tauri::command]
pub fn create_profile(state: State<'_, AppState>, name: String) -> AppResult<ProfilesResponse> {
    let resp = state.profiles.create_profile(&name)?;
    let _ = state.library.get_library()?;
    Ok(resp)
}

#[tauri::command]
pub fn switch_profile(state: State<'_, AppState>, name: String) -> AppResult<LibraryResponse> {
    let _ = state.profiles.switch_profile(&name)?;
    state.library.get_library()
}
