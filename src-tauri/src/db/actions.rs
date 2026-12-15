use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::AppError;
use crate::models::{ActionInput, ActionRow, ActionSettingsInput, ActionView, EnvironmentInfo};
use crate::services::placeholders;

const SELECT_ACTIONS: &str =
    "SELECT a.id, a.slug, a.label, a.kind, a.argv_json, a.requires_json,
            (a.enabled AND COALESCE(p.enabled, 1)) AS enabled,
            a.builtin, a.sort_order, a.session_mode, a.shortcut,
            a.source, a.project_id, a.pack_id, p.name AS pack_name
     FROM actions a
     LEFT JOIN project_action_packs p ON p.id = a.pack_id";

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
        shortcut: row.get(10)?,
        source: row.get(11)?,
        project_id: row.get(12)?,
        pack_id: row.get(13)?,
        pack_name: row.get(14)?,
    })
}

pub fn list_rows(connection: &Connection) -> Result<Vec<ActionRow>, AppError> {
    let sql = format!("{SELECT_ACTIONS} ORDER BY a.sort_order, a.label");
    let mut statement = connection.prepare(&sql)?;

    let rows = statement.query_map([], map_row)?;
    let mut actions = Vec::new();
    for row in rows {
        actions.push(row?);
    }

    Ok(actions)
}

pub fn get_row(connection: &Connection, slug: &str) -> Result<ActionRow, AppError> {
    let sql = format!("{SELECT_ACTIONS} WHERE a.slug = ?1");
    let mut statement = connection.prepare(&sql)?;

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
        shortcut: action.shortcut.clone(),
        source: action.source.clone(),
        project_id: action.project_id,
        pack_id: action.pack_id.clone(),
        pack_name: action.pack_name.clone(),
        visible: action.enabled,
        required_url_keys: placeholders::required_url_keys(&action.argv),
        available: reasons.is_empty(),
        reason: if reasons.is_empty() {
            None
        } else {
            Some(reasons.join("; "))
        },
    }
}

fn has_command(environment: &EnvironmentInfo, name: &str) -> bool {
    crate::services::environment::resolve_command(environment, name).is_some()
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

pub fn update_preferences(
    connection: &Connection,
    preferences: &[ActionSettingsInput],
) -> Result<(), AppError> {
    let mut shortcuts = std::collections::HashSet::new();

    for preference in preferences {
        let action = get_row(connection, &preference.slug)?;
        if action.source == "project-pack" {
            return Err(AppError::msg(
                "As accións dun pack de proxecto xestiónanse desde o ficheiro",
            ));
        }
        if let Some(shortcut) = preference.shortcut.as_deref() {
            if !matches!(shortcut, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") {
                return Err(AppError::msg("Os atallos deben ser díxitos do 1 ao 9"));
            }
            if !shortcuts.insert(shortcut.to_string()) {
                return Err(AppError::msg("Non pode haber dous atallos iguais"));
            }
        }
    }

    let transaction = connection.unchecked_transaction()?;
    for preference in preferences {
        let changed = transaction.execute(
            "UPDATE actions
             SET enabled = ?1,
                 shortcut = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE slug = ?3",
            params![
                preference.enabled as i64,
                preference.shortcut.as_deref(),
                preference.slug
            ],
        )?;

        if changed == 0 {
            return Err(AppError::msg(format!(
                "A acción `{}` non existe",
                preference.slug
            )));
        }
    }
    transaction.commit()?;

    Ok(())
}

struct BuiltinDefault {
    slug: &'static str,
    label: &'static str,
    kind: &'static str,
    argv: &'static [&'static str],
    requires: &'static [&'static str],
    sort_order: i64,
    session_mode: &'static str,
}

const BUILTIN_DEFAULTS: &[BuiltinDefault] = &[
    BuiltinDefault {
        slug: "vscode",
        label: "VS Code",
        kind: "direct",
        argv: &["code", "-n", "{path}"],
        requires: &["code"],
        sort_order: 10,
        session_mode: "none",
    },
    BuiltinDefault {
        slug: "dolphin",
        label: "Dolphin",
        kind: "direct",
        argv: &["dolphin", "{path}"],
        requires: &["dolphin"],
        sort_order: 20,
        session_mode: "none",
    },
    BuiltinDefault {
        slug: "terminal",
        label: "Terminal",
        kind: "terminal",
        argv: &[],
        requires: &[],
        sort_order: 30,
        session_mode: "none",
    },
    BuiltinDefault {
        slug: "opencode",
        label: "OpenCode",
        kind: "terminal",
        argv: &["opencode"],
        requires: &["opencode"],
        sort_order: 40,
        session_mode: "latest_session",
    },
];

fn slug_exists(connection: &Connection, slug: &str) -> Result<bool, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM actions WHERE slug = ?1",
        [slug],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

fn slugify(label: &str) -> String {
    let mut slug = String::new();

    for ch in label.chars().flat_map(|ch| ch.to_lowercase()) {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            ch if ch.is_ascii_lowercase() || ch.is_ascii_digit() => ch,
            _ => '-',
        };

        if mapped == '-' {
            if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
        } else {
            slug.push(mapped);
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    if slug.is_empty() {
        "action".to_string()
    } else {
        slug
    }
}

fn unique_slug(connection: &Connection, base: &str) -> Result<String, AppError> {
    let mut candidate = base.to_string();
    let mut suffix = 2;
    while slug_exists(connection, &candidate)? {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    Ok(candidate)
}

fn validate_action_input(input: &ActionInput) -> Result<(), AppError> {
    if input.label.trim().is_empty() {
        return Err(AppError::msg("A acción debe ter un nome"));
    }
    if !matches!(input.kind.as_str(), "direct" | "terminal") {
        return Err(AppError::msg("O tipo de acción non é válido"));
    }
    if !matches!(input.session_mode.as_str(), "none" | "latest_session") {
        return Err(AppError::msg("O modo de sesión non é válido"));
    }
    if input.kind == "direct" && input.argv.is_empty() {
        return Err(AppError::msg("As accións directas necesitan un comando"));
    }
    if input.requires.iter().any(|required| required.trim().is_empty()) {
        return Err(AppError::msg("Os requisitos non poden estar baleiros"));
    }
    placeholders::validate_argv(&input.argv)
}

pub fn upsert_action(connection: &Connection, input: &ActionInput) -> Result<String, AppError> {
    validate_action_input(input)?;

    let label = input.label.trim();
    let requires: Vec<String> = input
        .requires
        .iter()
        .map(|required| required.trim().to_string())
        .filter(|required| !required.is_empty())
        .collect();

    let requested = input.slug.as_deref().unwrap_or("").trim();
    let slug = if requested.is_empty() {
        unique_slug(connection, &slugify(label))?
    } else {
        if !placeholders::is_valid_key(requested) {
            return Err(AppError::msg(
                "O slug só pode conter minúsculas, números, guións e guións baixos",
            ));
        }
        requested.to_string()
    };

    let argv_json = serde_json::to_string(&input.argv)?;
    let requires_json = serde_json::to_string(&requires)?;

    if slug_exists(connection, &slug)? {
        let existing = get_row(connection, &slug)?;
        if existing.source == "project-pack" {
            return Err(AppError::msg(
                "As accións dun pack de proxecto xestiónanse desde o ficheiro",
            ));
        }
        connection.execute(
            "UPDATE actions
             SET label = ?1,
                 kind = ?2,
                 argv_json = ?3,
                 requires_json = ?4,
                 session_mode = ?5,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE slug = ?6",
            params![
                label,
                input.kind,
                argv_json,
                requires_json,
                input.session_mode,
                slug
            ],
        )?;
    } else {
        let sort_order: i64 = connection.query_row(
            "SELECT COALESCE(MAX(sort_order), 0) + 10 FROM actions",
            [],
            |row| row.get(0),
        )?;
        connection.execute(
            "INSERT INTO actions
                (slug, label, kind, argv_json, requires_json, enabled, builtin, sort_order, session_mode)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, 0, ?6, ?7)",
            params![
                slug,
                label,
                input.kind,
                argv_json,
                requires_json,
                sort_order,
                input.session_mode
            ],
        )?;
    }

    Ok(slug)
}

pub fn delete_action(connection: &Connection, slug: &str) -> Result<(), AppError> {
    let action = get_row(connection, slug)?;
    if action.source == "project-pack" {
        return Err(AppError::msg(
            "As accións dun pack de proxecto xestiónanse desde o ficheiro",
        ));
    }
    if action.builtin {
        return Err(AppError::msg("As accións integradas non se poden borrar"));
    }

    let transaction = connection.unchecked_transaction()?;
    transaction.execute("DELETE FROM actions WHERE slug = ?1", [slug])?;
    transaction.execute(
        "UPDATE settings
         SET value = ''
         WHERE key = 'default_action' AND value = ?1",
        [slug],
    )?;
    transaction.commit()?;
    Ok(())
}

pub fn reset_action(connection: &Connection, slug: &str) -> Result<(), AppError> {
    let action = get_row(connection, slug)?;
    if !action.builtin {
        return Err(AppError::msg("Só se poden restaurar as accións integradas"));
    }

    let default = BUILTIN_DEFAULTS
        .iter()
        .find(|default| default.slug == slug)
        .ok_or_else(|| AppError::msg(format!("Non hai definición integrada para `{slug}`")))?;

    let argv_json = serde_json::to_string(default.argv)?;
    let requires_json = serde_json::to_string(default.requires)?;

    connection.execute(
        "UPDATE actions
         SET label = ?1,
             kind = ?2,
             argv_json = ?3,
             requires_json = ?4,
             sort_order = ?5,
             session_mode = ?6,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE slug = ?7",
        params![
            default.label,
            default.kind,
            argv_json,
            requires_json,
            default.sort_order,
            default.session_mode,
            slug
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        super::super::migrate(&connection).unwrap();
        connection
    }

    fn input(slug: Option<&str>, label: &str) -> ActionInput {
        ActionInput {
            slug: slug.map(str::to_string),
            label: label.to_string(),
            kind: "direct".to_string(),
            argv: vec!["xdg-open".to_string(), "{url:remote}".to_string()],
            requires: vec!["xdg-open".to_string()],
            session_mode: "none".to_string(),
        }
    }

    #[test]
    fn creates_updates_deletes_and_resets_actions() {
        let connection = connection();

        let slug = upsert_action(&connection, &input(None, "Web remota")).unwrap();
        assert_eq!(slug, "web-remota");
        let created = get_row(&connection, &slug).unwrap();
        assert!(!created.builtin);
        assert_eq!(created.argv, vec!["xdg-open", "{url:remote}"]);

        upsert_action(&connection, &input(Some(&slug), "Web remota 2")).unwrap();
        assert_eq!(get_row(&connection, &slug).unwrap().label, "Web remota 2");

        upsert_action(&connection, &input(Some("vscode"), "VS Code custom")).unwrap();
        reset_action(&connection, "vscode").unwrap();
        let restored = get_row(&connection, "vscode").unwrap();
        assert_eq!(restored.label, "VS Code");
        assert_eq!(restored.argv, vec!["code", "-n", "{path}"]);

        delete_action(&connection, &slug).unwrap();
        assert!(get_row(&connection, &slug).is_err());
        assert!(delete_action(&connection, "vscode").is_err());
    }

    #[test]
    fn rejects_unknown_placeholders() {
        let connection = connection();
        let mut invalid = input(None, "Inválida");
        invalid.argv = vec!["{desconocido}".to_string()];
        assert!(upsert_action(&connection, &invalid).is_err());
    }

    #[test]
    fn resolves_required_commands_from_the_search_path() {
        use std::collections::BTreeMap;

        let action = ActionRow {
            id: 1,
            slug: "web".to_string(),
            label: "Web".to_string(),
            kind: "direct".to_string(),
            argv: vec!["xdg-open".to_string(), "{url:remote}".to_string()],
            requires: vec!["sh".to_string()],
            enabled: true,
            builtin: false,
            sort_order: 0,
            session_mode: "none".to_string(),
            shortcut: None,
            source: "custom".to_string(),
            project_id: None,
            pack_id: None,
            pack_name: None,
        };
        let environment = EnvironmentInfo {
            shell: "/bin/bash".to_string(),
            login_path: "/bin:/usr/bin".to_string(),
            search_path: "/bin:/usr/bin".to_string(),
            terminal: None,
            commands: BTreeMap::new(),
            desktop: None,
            session_type: None,
        };

        let view = to_view(&action, &environment);
        assert!(view.available, "reason: {:?}", view.reason);
    }
}
