use tauri::State;

use crate::db;
use crate::error::AppError;
use crate::models::{ActionInput, ActionSettingsInput, ActionView};
use crate::state::AppState;

pub(crate) fn action_views(state: &AppState) -> Result<Vec<ActionView>, AppError> {
    let environment = state.environment();
    let connection = db::lock(&state.db)?;
    let rows = db::actions::list_rows(&connection)?;

    Ok(rows
        .iter()
        .map(|row| db::actions::to_view(row, &environment))
        .collect())
}

#[tauri::command]
pub fn list_actions(state: State<'_, AppState>) -> Result<Vec<ActionView>, AppError> {
    Ok(action_views(state.inner())?
        .into_iter()
        .filter(|action| action.project_id.is_none())
        .collect())
}

#[tauri::command]
pub fn update_action_settings(
    state: State<'_, AppState>,
    actions: Vec<ActionSettingsInput>,
) -> Result<Vec<ActionView>, AppError> {
    {
        let connection = db::lock(&state.db)?;
        db::actions::update_preferences(&connection, &actions)?;
    }
    action_views(state.inner())
}

#[tauri::command]
pub fn upsert_action(
    state: State<'_, AppState>,
    input: ActionInput,
) -> Result<Vec<ActionView>, AppError> {
    {
        let connection = db::lock(&state.db)?;
        db::actions::upsert_action(&connection, &input)?;
    }
    action_views(state.inner())
}

#[tauri::command]
pub fn delete_action(
    state: State<'_, AppState>,
    slug: String,
) -> Result<Vec<ActionView>, AppError> {
    {
        let connection = db::lock(&state.db)?;
        db::actions::delete_action(&connection, &slug)?;
    }
    action_views(state.inner())
}

#[tauri::command]
pub fn reset_action(
    state: State<'_, AppState>,
    slug: String,
) -> Result<Vec<ActionView>, AppError> {
    {
        let connection = db::lock(&state.db)?;
        db::actions::reset_action(&connection, &slug)?;
    }
    action_views(state.inner())
}
