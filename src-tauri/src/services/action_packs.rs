use std::collections::HashSet;
use std::path::Path;

use rusqlite::Connection;
use serde::Deserialize;

use crate::db;
use crate::error::AppError;
use crate::services::placeholders;

use db::action_packs::{PackActionDefinition, PackMeta};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActionPackManifest {
    schema_version: i64,
    id: String,
    name: String,
    version: Option<String>,
    project_path: String,
    #[serde(default)]
    actions: Vec<ActionPackManifestAction>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActionPackManifestAction {
    slug: String,
    label: String,
    kind: String,
    #[serde(default)]
    argv: Vec<String>,
    #[serde(default)]
    requires: Vec<String>,
    #[serde(default = "default_session_mode")]
    session_mode: String,
    shortcut: Option<String>,
}

fn default_session_mode() -> String {
    "none".to_string()
}

fn valid_pack_id(id: &str) -> bool {
    let mut chars = id.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() || first.is_ascii_digit() => {}
        _ => return false,
    }
    chars.all(|ch| {
        ch.is_ascii_lowercase()
            || ch.is_ascii_digit()
            || matches!(ch, '.' | '_' | '-')
    })
}

fn validate_manifest(manifest: &ActionPackManifest) -> Result<(), AppError> {
    if manifest.schema_version != 1 {
        return Err(AppError::msg(format!(
            "schemaVersion non soportada: {}",
            manifest.schema_version
        )));
    }
    if !valid_pack_id(&manifest.id) {
        return Err(AppError::msg(
            "O id do pack só pode conter minúsculas, números, ., - e _",
        ));
    }
    if manifest.name.trim().is_empty() {
        return Err(AppError::msg("O pack debe ter un nome"));
    }
    if manifest.project_path.trim().is_empty() {
        return Err(AppError::msg("O pack debe indicar projectPath"));
    }
    if manifest.actions.is_empty() {
        return Err(AppError::msg("O pack debe ter polo menos unha acción"));
    }

    let mut slugs = HashSet::new();
    for action in &manifest.actions {
        if !placeholders::is_valid_key(&action.slug) {
            return Err(AppError::msg(format!(
                "O slug da acción `{}` non é válido",
                action.slug
            )));
        }
        if !slugs.insert(action.slug.clone()) {
            return Err(AppError::msg(format!(
                "A acción `{}` está duplicada no pack",
                action.slug
            )));
        }
        if action.label.trim().is_empty() {
            return Err(AppError::msg(format!(
                "A acción `{}` non ten nome",
                action.slug
            )));
        }
        if !matches!(action.kind.as_str(), "direct" | "terminal") {
            return Err(AppError::msg(format!(
                "O tipo da acción `{}` non é válido",
                action.slug
            )));
        }
        if action.kind == "direct" && action.argv.is_empty() {
            return Err(AppError::msg(format!(
                "A acción directa `{}` necesita un comando",
                action.slug
            )));
        }
        if !matches!(action.session_mode.as_str(), "none" | "latest_session") {
            return Err(AppError::msg(format!(
                "O modo de sesión da acción `{}` non é válido",
                action.slug
            )));
        }
        if action
            .requires
            .iter()
            .any(|required| required.trim().is_empty())
        {
            return Err(AppError::msg(format!(
                "Os requisitos da acción `{}` non poden estar baleiros",
                action.slug
            )));
        }
        if let Some(shortcut) = action.shortcut.as_deref() {
            if !matches!(shortcut, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") {
                return Err(AppError::msg(format!(
                    "O atallo da acción `{}` debe ser un díxito do 1 ao 9",
                    action.slug
                )));
            }
        }
        placeholders::validate_argv(&action.argv)?;
    }

    Ok(())
}

fn find_project(connection: &Connection, project_path: &str) -> Result<Option<i64>, AppError> {
    if let Some(id) = db::projects::find_by_path(connection, project_path)? {
        return Ok(Some(id));
    }
    if let Ok(canonical) = std::fs::canonicalize(project_path) {
        return db::projects::find_by_path(connection, &canonical.to_string_lossy());
    }
    Ok(None)
}

fn parse_pack(path: &Path) -> Result<ActionPackManifest, AppError> {
    let content = std::fs::read_to_string(path)?;
    let manifest: ActionPackManifest = serde_json::from_str(&content)?;
    validate_manifest(&manifest)?;
    Ok(manifest)
}

pub fn reload(connection: &Connection, config_dir: &Path) -> Result<Vec<String>, AppError> {
    let directory = config_dir.join("action-packs");
    std::fs::create_dir_all(&directory)?;

    let mut files = Vec::new();
    for entry in std::fs::read_dir(&directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) == Some("json") {
            files.push(path);
        }
    }
    files.sort();

    let mut errors = Vec::new();
    let mut keep_paths = HashSet::new();

    for path in files {
        let path_string = path.to_string_lossy().to_string();
        keep_paths.insert(path_string.clone());

        let manifest = match parse_pack(&path) {
            Ok(manifest) => manifest,
            Err(error) => {
                errors.push(format!("{path_string}: {error}"));
                continue;
            }
        };

        let project_id = match find_project(connection, &manifest.project_path) {
            Ok(Some(id)) => id,
            Ok(None) => {
                errors.push(format!(
                    "{path_string}: non se atopou o proxecto `{}`",
                    manifest.project_path
                ));
                continue;
            }
            Err(error) => {
                errors.push(format!("{path_string}: {error}"));
                continue;
            }
        };

        let actions: Vec<PackActionDefinition> = manifest
            .actions
            .iter()
            .map(|action| PackActionDefinition {
                slug: action.slug.clone(),
                label: action.label.trim().to_string(),
                kind: action.kind.clone(),
                argv: action.argv.clone(),
                requires: action
                    .requires
                    .iter()
                    .map(|required| required.trim().to_string())
                    .filter(|required| !required.is_empty())
                    .collect(),
                session_mode: action.session_mode.clone(),
                shortcut: action.shortcut.clone(),
            })
            .collect();

        let pack = PackMeta {
            id: &manifest.id,
            name: manifest.name.trim(),
            version: manifest.version.as_deref(),
            path: &path_string,
            project_id,
        };

        match db::action_packs::sync_pack(connection, &pack, &actions) {
            Ok(warnings) => {
                for warning in warnings {
                    errors.push(format!("{path_string}: {warning}"));
                }
            }
            Err(error) => errors.push(format!("{path_string}: {error}")),
        }
    }

    db::action_packs::delete_missing(connection, &keep_paths)?;
    Ok(errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use serde_json::json;

    use crate::db;

    #[test]
    fn loads_pack_by_project_path_and_removes_it_when_the_file_is_gone() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("project-manager-pack-loader-{stamp}"));
        let project_path = root.join("project");
        let config_dir = root.join("config");
        let packs_dir = config_dir.join("action-packs");
        fs::create_dir_all(&project_path).unwrap();
        fs::create_dir_all(&packs_dir).unwrap();

        let database = db::open(&root.join("test.db")).unwrap();
        let connection = db::lock(&database).unwrap();
        let project_id = db::projects::insert(
            &connection,
            &project_path.to_string_lossy(),
            "project",
            "folder",
            None,
            None,
            None,
        )
        .unwrap();

        let manifest = json!({
            "schemaVersion": 1,
            "id": "test-pack",
            "name": "Test pack",
            "version": "1.0.0",
            "projectPath": project_path.to_string_lossy(),
            "actions": [{
                "slug": "web",
                "label": "Web",
                "kind": "direct",
                "argv": ["xdg-open", "{url:remote}"],
                "requires": ["xdg-open"]
            }]
        });
        let pack_path = packs_dir.join("test-pack.json");
        fs::write(&pack_path, serde_json::to_string_pretty(&manifest).unwrap()).unwrap();

        assert!(reload(&connection, &config_dir).unwrap().is_empty());
        let row = db::actions::get_row(&connection, "pack:test-pack:web").unwrap();
        assert_eq!(row.source, "project-pack");
        assert_eq!(row.project_id, Some(project_id));
        assert!(row.enabled);

        db::action_packs::set_enabled(&connection, "test-pack", false).unwrap();
        assert!(!db::actions::get_row(&connection, "pack:test-pack:web")
            .unwrap()
            .enabled);

        fs::remove_file(&pack_path).unwrap();
        assert!(reload(&connection, &config_dir).unwrap().is_empty());
        assert!(db::actions::get_row(&connection, "pack:test-pack:web").is_err());

        drop(connection);
        drop(database);
        let _ = fs::remove_dir_all(&root);
    }
}
