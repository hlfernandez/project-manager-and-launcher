use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::AppError;
use crate::models::{ActionRow, ActionView, EnvironmentInfo};

fn map_row(row: &Row<'_>) -> rusqlite::Result<ActionRow> {
    let argv_json: String = row.get(4)?;
    let requires_json: String = row.get(5)?;

    Ok(ActionRow {
        id: row.get(0)?,
        slug: row.get(1)?,
        label: row.get(2)?,
        kind: row.get(3)?,
        argv: serde_json::from_str(&argv_json).unwrap_or_default(),
        requires: serde_json::from_str(&requires_json).unwrap_or_default(),
        enabled: row.get::<_, i64>(6)? != 0,
        builtin: row.get::<_, i64>(7)? != 0,
        sort_order: row.get(8)?,
        session_mode: row.get(9)?,
    })
}

pub fn list_rows(connection: &Connection) -> Result<Vec<ActionRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, slug, label, kind, argv_json, requires_json, enabled, builtin, sort_order, session_mode
         FROM actions
         ORDER BY sort_order, label",
    )?;

    let rows = statement.query_map([], map_row)?;
    let mut actions = Vec::new();
    for row in rows {
        actions.push(row?);
    }

    Ok(actions)
}

pub fn get_row(connection: &Connection, slug: &str) -> Result<ActionRow, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, slug, label, kind, argv_json, requires_json, enabled, builtin, sort_order, session_mode
         FROM actions
         WHERE slug = ?1",
    )?;

    statement
        .query_row([slug], map_row)
        .optional()?
        .ok_or_else(|| AppError::msg(format!("A acción `{slug}` non existe")))
}

pub fn to_view(action: &ActionRow, environment: &EnvironmentInfo) -> ActionView {
    let mut reasons = Vec::new();

    if !action.enabled {
        reasons.push("desactivada".to_string());
    }

    if action.kind == "terminal" && environment.terminal.is_none() {
        reasons.push("non se atopou un emulador de terminal".to_string());
    }

    for required in &action.requires {
        if !has_command(environment, required) {
            reasons.push(format!("non se atopou o binario `{required}`"));
        }
    }

    ActionView {
        slug: action.slug.clone(),
        label: action.label.clone(),
        kind: action.kind.clone(),
        argv: action.argv.clone(),
        requires: action.requires.clone(),
        enabled: action.enabled,
        builtin: action.builtin,
        sort_order: action.sort_order,
        session_mode: action.session_mode.clone(),
        available: reasons.is_empty(),
        reason: if reasons.is_empty() {
            None
        } else {
            Some(reasons.join("; "))
        },
    }
}

fn has_command(environment: &EnvironmentInfo, name: &str) -> bool {
    environment
        .commands
        .get(name)
        .and_then(|value| value.as_ref())
        .is_some()
}

#[allow(dead_code)]
pub fn set_enabled(connection: &Connection, slug: &str, enabled: bool) -> Result<(), AppError> {
    connection.execute(
        "UPDATE actions
         SET enabled = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE slug = ?2",
        params![enabled as i64, slug],
    )?;
    Ok(())
}
