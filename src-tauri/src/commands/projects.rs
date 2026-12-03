use std::path::Path;

use tauri::State;

use crate::db;
use crate::error::AppError;
use crate::models::{ProjectView, UpdateProjectInput};
use crate::services::scanner;
use crate::state::AppState;

#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> Result<Vec<ProjectView>, AppError> {
    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;
    db::projects::list(&connection, &actions)
}

#[tauri::command]
pub fn get_project(state: State<'_, AppState>, id: i64) -> Result<ProjectView, AppError> {
    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;
    db::projects::get(&connection, id, &actions)
}

#[tauri::command]
pub fn add_project(state: State<'_, AppState>, path: String) -> Result<ProjectView, AppError> {
    add_project_internal(state.inner(), &path)
}

pub fn add_project_internal(state: &AppState, path: &str) -> Result<ProjectView, AppError> {
    let canonical = std::fs::canonicalize(path)
        .map_err(|_| AppError::msg(format!("A ruta non existe: {path}")))?;

    if !canonical.is_dir() {
        return Err(AppError::msg("A ruta non é unha carpeta"));
    }

    let path_string = canonical.to_string_lossy().to_string();
    let actions = super::actions::action_views(state)?;

    {
        let connection = db::lock(&state.db)?;
        if let Some(id) = db::projects::find_by_path(&connection, &path_string)? {
            return db::projects::get(&connection, id, &actions);
        }
    }

    let detected = scanner::inspect(&canonical);
    let name = canonical
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("proxecto")
        .to_string();

    let connection = db::lock(&state.db)?;
    let id = db::projects::insert(
        &connection,
        &path_string,
        &name,
        &detected.kind,
        detected.tech.as_deref(),
        detected.remote_url.as_deref(),
        detected.default_branch.as_deref(),
    )?;

    if let Some(git) = &detected.git {
        db::projects::upsert_git(&connection, id, git)?;
    }

    db::projects::get(&connection, id, &actions)
}

#[tauri::command]
pub fn update_project(
    state: State<'_, AppState>,
    input: UpdateProjectInput,
) -> Result<ProjectView, AppError> {
    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;
    let current = db::projects::get(&connection, input.id, &[])?;

    let name = input.name.unwrap_or(current.name);
    let notes = input.notes.unwrap_or(current.notes);
    let favorite = input.favorite.unwrap_or(current.favorite);
    let archived = input.archived.unwrap_or(current.archived);
    let default_action = match input.default_action_slug {
        Some(value) if value.is_empty() => None,
        Some(value) => Some(value),
        None => current.default_action_slug,
    };

    db::projects::update_metadata(
        &connection,
        input.id,
        &name,
        &notes,
        favorite,
        archived,
        default_action.as_deref(),
    )?;

    db::projects::get(&connection, input.id, &actions)
}

#[tauri::command]
pub fn archive_project(
    state: State<'_, AppState>,
    id: i64,
    archived: bool,
) -> Result<ProjectView, AppError> {
    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;
    let current = db::projects::get(&connection, id, &[])?;

    db::projects::update_metadata(
        &connection,
        id,
        &current.name,
        &current.notes,
        current.favorite,
        archived,
        current.default_action_slug.as_deref(),
    )?;

    db::projects::get(&connection, id, &actions)
}

#[tauri::command]
pub fn set_project_tags(
    state: State<'_, AppState>,
    id: i64,
    tags: Vec<String>,
) -> Result<ProjectView, AppError> {
    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;
    db::projects::set_tags(&connection, id, &tags)?;
    db::projects::get(&connection, id, &actions)
}

#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    let connection = db::lock(&state.db)?;
    db::projects::delete(&connection, id)
}

#[tauri::command]
pub fn refresh_project(state: State<'_, AppState>, id: i64) -> Result<ProjectView, AppError> {
    let path = {
        let connection = db::lock(&state.db)?;
        db::projects::get(&connection, id, &[])?.path
    };

    let detected = scanner::inspect(Path::new(&path));
    let actions = super::actions::action_views(state.inner())?;
    let connection = db::lock(&state.db)?;

    db::projects::update_detected(
        &connection,
        id,
        &detected.kind,
        detected.tech.as_deref(),
        detected.remote_url.as_deref(),
        detected.default_branch.as_deref(),
    )?;

    if let Some(git) = &detected.git {
        db::projects::upsert_git(&connection, id, git)?;
    }

    db::projects::get(&connection, id, &actions)
}
