use std::collections::BTreeMap;

use tauri::State;

use crate::db;
use crate::error::AppError;
use crate::models::EnvironmentInfo;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<BTreeMap<String, String>, AppError> {
    let connection = db::lock(&state.db)?;
    db::settings::get_all(&connection)
}

#[tauri::command]
pub fn update_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<BTreeMap<String, String>, AppError> {
    let connection = db::lock(&state.db)?;
    db::settings::set(&connection, &key, &value)?;
    db::settings::get_all(&connection)
}

#[tauri::command]
pub fn get_environment(state: State<'_, AppState>) -> EnvironmentInfo {
    state.environment()
}

#[tauri::command]
pub fn detect_environment(state: State<'_, AppState>) -> EnvironmentInfo {
    state.refresh_environment()
}
