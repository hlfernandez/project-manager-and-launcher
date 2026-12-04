use tauri::State;

use crate::db;
use crate::error::AppError;
use crate::models::ScanSummary;
use crate::services::scanner;
use crate::state::AppState;

#[tauri::command]
pub fn scan_roots(
    state: State<'_, AppState>,
    roots: Option<Vec<String>>,
    max_depth: Option<usize>,
) -> Result<ScanSummary, AppError> {
    let root_list: Vec<String> = if let Some(roots) = roots.filter(|values| !values.is_empty()) {
        roots
    } else {
        let connection = db::lock(&state.db)?;
        db::scan_roots::list_enabled(&connection)?
            .into_iter()
            .map(|path| path.to_string_lossy().to_string())
            .collect()
    };

    let max_depth = max_depth.unwrap_or(3);
    let mut summary = ScanSummary {
        found: 0,
        updated: 0,
        skipped: 0,
        errors: Vec::new(),
    };

    for root in root_list {
        let root_path = match std::fs::canonicalize(&root) {
            Ok(path) => path,
            Err(error) => {
                summary.errors.push(format!("{root}: {error}"));
                continue;
            }
        };

        let (found, skipped, errors) = scanner::scan(&root_path, max_depth);
        summary.skipped += skipped;
        summary.errors.extend(errors);

        for path in found {
            let detected = scanner::inspect(&path);
            let path_string = path.to_string_lossy().to_string();
            let connection = db::lock(&state.db)?;

            let id = if let Some(id) = db::projects::find_by_path(&connection, &path_string)? {
                db::projects::update_detected(
                    &connection,
                    id,
                    &detected.kind,
                    detected.tech.as_deref(),
                    detected.remote_url.as_deref(),
                    detected.default_branch.as_deref(),
                )?;
                summary.updated += 1;
                id
            } else {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("proxecto")
                    .to_string();
                let id = db::projects::insert(
                    &connection,
                    &path_string,
                    &name,
                    &detected.kind,
                    detected.tech.as_deref(),
                    detected.remote_url.as_deref(),
                    detected.default_branch.as_deref(),
                )?;
                summary.found += 1;
                id
            };

            if let Some(git) = &detected.git {
                db::projects::upsert_git(&connection, id, git)?;
            } else {
                db::projects::clear_git(&connection, id)?;
            }
        }
    }

    Ok(summary)
}
