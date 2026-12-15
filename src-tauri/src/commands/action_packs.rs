use tauri::State;

use crate::db;
use crate::error::AppError;
use crate::models::ProjectView;
use crate::services;
use crate::state::AppState;

#[tauri::command]
pub fn reload_project_action_packs(
    state: State<'_, AppState>,
) -> Result<Vec<String>, AppError> {
    let connection = db::lock(&state.db)?;
    services::action_packs::reload(&connection, &state.paths.config_dir)
}

#[tauri::command]
pub fn set_project_action_pack_enabled(
    state: State<'_, AppState>,
    pack_id: String,
    enabled: bool,
) -> Result<ProjectView, AppError> {
    let project_id = {
        let connection = db::lock(&state.db)?;
        db::action_packs::set_enabled(&connection, &pack_id, enabled)?;
        db::action_packs::project_for_pack(&connection, &pack_id)?
    };

    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;
    db::projects::get(&connection, project_id, &actions)
}
