use tauri::State;

use crate::db;
use crate::error::AppError;
use crate::models::LaunchResult;
use crate::services::launcher;
use crate::state::AppState;

#[tauri::command]
pub fn launch_project(
    state: State<'_, AppState>,
    project_id: i64,
    action_slug: String,
) -> Result<LaunchResult, AppError> {
    let actions = super::actions::action_views(state.inner())?;
    let environment = state.environment();

    let (project, action) = {
        let connection = db::lock(&state.db)?;
        let project = db::projects::get(&connection, project_id, &actions)?;
        let action = db::actions::get_row(&connection, &action_slug)?;
        if let Some(action_project_id) = action.project_id {
            if action_project_id != project_id {
                return Err(AppError::msg(
                    "A acción pertence a outro proxecto",
                ));
            }
        }
        (project, action)
    };

    let result = launcher::launch(&project, &action, &environment);

    let connection = db::lock(&state.db)?;
    match &result {
        Ok(_) => {
            db::projects::touch_opened(&connection, project_id)?;
            db::projects::log_launch(&connection, project_id, &action_slug, true, None)?;
        }
        Err(error) => {
            let message = error.to_string();
            db::projects::log_launch(&connection, project_id, &action_slug, false, Some(&message))?;
        }
    }

    result
}
