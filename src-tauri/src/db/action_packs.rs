use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

pub struct PackMeta<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub version: Option<&'a str>,
    pub path: &'a str,
    pub project_id: i64,
}

pub struct PackActionDefinition {
    pub slug: String,
    pub label: String,
    pub kind: String,
    pub argv: Vec<String>,
    pub requires: Vec<String>,
    pub session_mode: String,
    pub shortcut: Option<String>,
}

pub fn sync_pack(
    connection: &Connection,
    pack: &PackMeta<'_>,
    actions: &[PackActionDefinition],
) -> Result<Vec<String>, AppError> {
    let transaction = connection.unchecked_transaction()?;

    let existing_enabled: Option<i64> = transaction
        .query_row(
            "SELECT enabled FROM project_action_packs WHERE id = ?1",
            [pack.id],
            |row| row.get(0),
        )
        .optional()?;
    let enabled = existing_enabled.unwrap_or(1);

    transaction.execute(
        "DELETE FROM project_action_packs WHERE path = ?1 AND id <> ?2",
        params![pack.path, pack.id],
    )?;
    transaction.execute(
        "INSERT INTO project_action_packs
            (id, name, version, path, project_id, enabled, loaded_at, error)
         VALUES
            (?1, ?2, ?3, ?4, ?5, ?6, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            version = excluded.version,
            path = excluded.path,
            project_id = excluded.project_id,
            loaded_at = excluded.loaded_at,
            error = NULL",
        params![
            pack.id,
            pack.name,
            pack.version,
            pack.path,
            pack.project_id,
            enabled
        ],
    )?;

    let mut external_shortcuts = HashSet::new();
    {
        let mut statement = transaction.prepare(
            "SELECT shortcut
             FROM actions
             WHERE shortcut IS NOT NULL
               AND (pack_id IS NULL OR pack_id <> ?1)",
        )?;
        let rows = statement.query_map([pack.id], |row| row.get::<_, String>(0))?;
        for row in rows {
            external_shortcuts.insert(row?);
        }
    }

    let mut used_shortcuts = HashSet::new();
    let mut kept_slugs = HashSet::new();
    let mut warnings = Vec::new();

    for action in actions {
        let slug = format!("pack:{}:{}", pack.id, action.slug);
        let existing = transaction
            .query_row(
                "SELECT source, pack_id, sort_order
                 FROM actions
                 WHERE slug = ?1",
                [&slug],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()?;

        if let Some((source, pack_id, _)) = &existing {
            if source != "project-pack" || pack_id.as_deref() != Some(pack.id) {
                warnings.push(format!(
                    "A acción `{}` xa existe fóra do pack e non se importou",
                    action.slug
                ));
                continue;
            }
        }

        let mut shortcut = action.shortcut.clone();
        if let Some(value) = &shortcut {
            if external_shortcuts.contains(value)
                || used_shortcuts.contains(value)
            {
                warnings.push(format!(
                    "O atallo {} da acción `{}` xa está en uso; impórtase sen atallo",
                    value, action.slug
                ));
                shortcut = None;
            } else {
                used_shortcuts.insert(value.clone());
            }
        }

        let argv_json = serde_json::to_string(&action.argv)?;
        let requires_json = serde_json::to_string(&action.requires)?;
        let sort_order = match existing {
            Some((_, _, sort_order)) => sort_order,
            None => transaction.query_row(
                "SELECT COALESCE(MAX(sort_order), 0) + 10 FROM actions",
                [],
                |row| row.get(0),
            )?,
        };

        transaction.execute(
            "INSERT INTO actions
                (slug, label, kind, argv_json, requires_json, enabled, builtin,
                 sort_order, session_mode, shortcut, source, project_id, pack_id)
             VALUES
                (?1, ?2, ?3, ?4, ?5, 1, 0, ?6, ?7, ?8, 'project-pack', ?9, ?10)
             ON CONFLICT(slug) DO UPDATE SET
                label = excluded.label,
                kind = excluded.kind,
                argv_json = excluded.argv_json,
                requires_json = excluded.requires_json,
                session_mode = excluded.session_mode,
                shortcut = excluded.shortcut,
                source = 'project-pack',
                project_id = excluded.project_id,
                pack_id = excluded.pack_id,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![
                slug,
                action.label,
                action.kind,
                argv_json,
                requires_json,
                sort_order,
                action.session_mode,
                shortcut,
                pack.project_id,
                pack.id
            ],
        )?;

        kept_slugs.insert(slug);
    }

    let mut statement = transaction.prepare("SELECT slug FROM actions WHERE pack_id = ?1")?;
    let rows = statement.query_map([pack.id], |row| row.get::<_, String>(0))?;
    let mut remove = Vec::new();
    for row in rows {
        let slug = row?;
        if !kept_slugs.contains(&slug) {
            remove.push(slug);
        }
    }
    drop(statement);
    for slug in remove {
        transaction.execute("DELETE FROM actions WHERE slug = ?1", [slug])?;
    }

    if !warnings.is_empty() {
        transaction.execute(
            "UPDATE project_action_packs SET error = ?1 WHERE id = ?2",
            params![warnings.join("; "), pack.id],
        )?;
    }

    transaction.commit()?;
    Ok(warnings)
}

pub fn project_for_pack(connection: &Connection, pack_id: &str) -> Result<i64, AppError> {
    connection
        .query_row(
            "SELECT project_id FROM project_action_packs WHERE id = ?1",
            [pack_id],
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten()
        .ok_or_else(|| AppError::msg(format!("O pack `{pack_id}` non existe ou non ten proxecto")))
}

pub fn set_enabled(connection: &Connection, pack_id: &str, enabled: bool) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE project_action_packs
         SET enabled = ?1
         WHERE id = ?2",
        params![enabled as i64, pack_id],
    )?;
    if changed == 0 {
        return Err(AppError::msg(format!("O pack `{pack_id}` non existe")));
    }
    Ok(())
}

pub fn delete_missing(connection: &Connection, keep_paths: &HashSet<String>) -> Result<(), AppError> {
    let mut statement = connection.prepare("SELECT id, path FROM project_action_packs")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut remove = Vec::new();
    for row in rows {
        let (id, path) = row?;
        if !keep_paths.contains(&path) {
            remove.push(id);
        }
    }
    drop(statement);

    for id in remove {
        connection.execute("DELETE FROM project_action_packs WHERE id = ?1", [id])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::actions::get_row;
    use crate::db::projects::insert;
    use rusqlite::Connection;
    use std::collections::HashSet;

    fn connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        super::super::migrate(&connection).unwrap();
        connection
    }

    fn meta<'a>(id: &'a str, path: &'a str, project_id: i64) -> PackMeta<'a> {
        PackMeta {
            id,
            name: "Test pack",
            version: Some("1.0.0"),
            path,
            project_id,
        }
    }

    fn action(slug: &str, shortcut: Option<&str>) -> PackActionDefinition {
        PackActionDefinition {
            slug: slug.to_string(),
            label: slug.to_string(),
            kind: "direct".to_string(),
            argv: vec!["true".to_string()],
            requires: Vec::new(),
            session_mode: "none".to_string(),
            shortcut: shortcut.map(str::to_string),
        }
    }

    #[test]
    fn syncs_pack_actions_and_respects_pack_enabled() {
        let connection = connection();
        let project_id = insert(
            &connection,
            "/tmp/project-manager-pack-test",
            "pack-test",
            "folder",
            None,
            None,
            None,
        )
        .unwrap();

        let warnings = sync_pack(
            &connection,
            &meta("test-pack", "/tmp/test-pack.json", project_id),
            &[action("web", Some("5"))],
        )
        .unwrap();
        assert!(warnings.is_empty());

        let slug = "pack:test-pack:web";
        let row = get_row(&connection, slug).unwrap();
        assert_eq!(row.source, "project-pack");
        assert_eq!(row.project_id, Some(project_id));
        assert_eq!(row.pack_id.as_deref(), Some("test-pack"));
        assert!(row.enabled);
        assert_eq!(row.shortcut.as_deref(), Some("5"));

        set_enabled(&connection, "test-pack", false).unwrap();
        assert!(!get_row(&connection, slug).unwrap().enabled);
        set_enabled(&connection, "test-pack", true).unwrap();
        assert!(get_row(&connection, slug).unwrap().enabled);

        delete_missing(&connection, &HashSet::new()).unwrap();
        assert!(get_row(&connection, slug).is_err());
    }

    #[test]
    fn avoids_shortcut_conflicts() {
        let connection = connection();
        let project_id = insert(
            &connection,
            "/tmp/project-manager-pack-shortcut-test",
            "pack-shortcut-test",
            "folder",
            None,
            None,
            None,
        )
        .unwrap();

        let warnings = sync_pack(
            &connection,
            &meta("test-pack-a", "/tmp/test-pack-a.json", project_id),
            &[action("one", Some("5"))],
        )
        .unwrap();
        assert!(warnings.is_empty());

        let warnings = sync_pack(
            &connection,
            &meta("test-pack-b", "/tmp/test-pack-b.json", project_id),
            &[action("two", Some("5"))],
        )
        .unwrap();
        assert!(!warnings.is_empty());
        assert!(get_row(&connection, "pack:test-pack-b:two")
            .unwrap()
            .shortcut
            .is_none());
    }
}
