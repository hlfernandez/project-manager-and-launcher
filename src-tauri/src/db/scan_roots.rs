use std::collections::HashSet;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::settings;
use crate::error::AppError;
use crate::models::{ScanRootInput, ScanRootView};

const SEEDED_KEY: &str = "scan_roots_seeded";

pub fn ensure_default(connection: &Connection, path: &Path) -> Result<(), AppError> {
    let seeded: Option<String> = connection
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [SEEDED_KEY],
            |row| row.get(0),
        )
        .optional()?;
    if seeded.is_some() {
        return Ok(());
    }

    let count: i64 =
        connection.query_row("SELECT COUNT(*) FROM scan_roots", [], |row| row.get(0))?;
    if count == 0 && path.is_dir() {
        connection.execute(
            "INSERT OR IGNORE INTO scan_roots (path, max_depth) VALUES (?1, 3)",
            [path.to_string_lossy().to_string()],
        )?;
    }

    settings::set(connection, SEEDED_KEY, "true")?;
    Ok(())
}

pub fn list(connection: &Connection) -> Result<Vec<ScanRootView>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, path, max_depth, enabled, last_scan_at
         FROM scan_roots
         ORDER BY path",
    )?;
    let rows = statement.query_map([], |row| {
        let path: String = row.get(1)?;
        Ok(ScanRootView {
            id: row.get(0)?,
            display_path: display_path(&path),
            path,
            max_depth: row.get(2)?,
            enabled: row.get::<_, i64>(3)? != 0,
            last_scan_at: row.get(4)?,
        })
    })?;

    let mut roots = Vec::new();
    for row in rows {
        roots.push(row?);
    }
    Ok(roots)
}

pub fn list_enabled(connection: &Connection) -> Result<Vec<ScanRootView>, AppError> {
    Ok(list(connection)?
        .into_iter()
        .filter(|root| root.enabled)
        .collect())
}

pub fn set_all(connection: &Connection, roots: &[ScanRootInput]) -> Result<(), AppError> {
    let mut normalized = Vec::with_capacity(roots.len());
    let mut paths = HashSet::new();

    for root in roots {
        if !(1..=6).contains(&root.max_depth) {
            return Err(AppError::msg(
                "A profundidade máxima debe estar entre 1 e 6",
            ));
        }
        let path = std::fs::canonicalize(root.path.trim())
            .map_err(|_| AppError::msg(format!("A ruta non existe: {}", root.path.trim())))?;
        if !path.is_dir() {
            return Err(AppError::msg(format!(
                "A ruta non é unha carpeta: {}",
                root.path.trim()
            )));
        }
        let path_string = path.to_string_lossy().to_string();
        if !paths.insert(path_string.clone()) {
            return Err(AppError::msg(format!(
                "A raíz `{path_string}` está duplicada"
            )));
        }
        normalized.push((path_string, root.max_depth, root.enabled));
    }

    let transaction = connection.unchecked_transaction()?;

    for (path, max_depth, enabled) in &normalized {
        transaction.execute(
            "INSERT INTO scan_roots (path, max_depth, enabled)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(path) DO UPDATE SET
                max_depth = excluded.max_depth,
                enabled = excluded.enabled",
            params![path, max_depth, *enabled as i64],
        )?;
    }

    let mut statement = transaction.prepare("SELECT path FROM scan_roots")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut remove = Vec::new();
    for row in rows {
        let path = row?;
        if !paths.contains(&path) {
            remove.push(path);
        }
    }
    drop(statement);

    for path in remove {
        transaction.execute("DELETE FROM scan_roots WHERE path = ?1", [path])?;
    }

    transaction.commit()?;
    Ok(())
}

pub fn touch_scanned(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE scan_roots
         SET last_scan_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

fn display_path(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if let Some(rest) = path.strip_prefix(&home) {
            if rest.is_empty() || rest.starts_with('/') {
                return format!("~{rest}");
            }
        }
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        super::super::migrate(&connection).unwrap();
        connection
    }

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("project-manager-scan-roots-{name}-{stamp}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn seeds_default_once_and_respects_removal() {
        let connection = connection();
        let root = temp_dir("default");

        ensure_default(&connection, &root).unwrap();
        assert_eq!(list(&connection).unwrap().len(), 1);

        set_all(&connection, &[]).unwrap();
        ensure_default(&connection, &root).unwrap();
        assert!(list(&connection).unwrap().is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stores_depth_and_enabled_state() {
        let connection = connection();
        let first = temp_dir("first");
        let second = temp_dir("second");

        set_all(
            &connection,
            &[
                ScanRootInput {
                    path: first.to_string_lossy().to_string(),
                    max_depth: 2,
                    enabled: true,
                },
                ScanRootInput {
                    path: second.to_string_lossy().to_string(),
                    max_depth: 5,
                    enabled: false,
                },
            ],
        )
        .unwrap();

        let roots = list(&connection).unwrap();
        assert_eq!(roots.len(), 2);
        assert_eq!(roots[0].max_depth, 2);
        assert!(roots[0].enabled);
        assert!(!roots[1].enabled);
        assert_eq!(list_enabled(&connection).unwrap().len(), 1);

        set_all(
            &connection,
            &[ScanRootInput {
                path: first.to_string_lossy().to_string(),
                max_depth: 4,
                enabled: false,
            }],
        )
        .unwrap();
        let roots = list(&connection).unwrap();
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].max_depth, 4);
        assert!(!roots[0].enabled);

        let _ = fs::remove_dir_all(&first);
        let _ = fs::remove_dir_all(&second);
    }
}
