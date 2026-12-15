pub mod action_packs;
pub mod actions;
pub mod projects;
pub mod scan_roots;
pub mod settings;

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

use crate::error::AppError;

pub type Db = Arc<Mutex<Connection>>;

pub fn open(path: &Path) -> Result<Db, AppError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let connection = Connection::open(path)?;
    connection.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA synchronous = NORMAL;",
    )?;

    migrate(&connection)?;

    Ok(Arc::new(Mutex::new(connection)))
}

pub fn lock(db: &Db) -> Result<MutexGuard<'_, Connection>, AppError> {
    db.lock()
        .map_err(|_| AppError::msg("A base de datos está bloqueada"))
}

fn migrate(connection: &Connection) -> Result<(), AppError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version    INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        );",
    )?;

    let current: i64 = connection.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;

    let migrations: &[(i64, &str)] = &[
        (1, include_str!("../../migrations/0001_init.sql")),
        (
            2,
            include_str!("../../migrations/0002_action_session_mode.sql"),
        ),
        (
            3,
            include_str!("../../migrations/0003_action_preferences.sql"),
        ),
        (
            4,
            include_str!("../../migrations/0004_project_urls.sql"),
        ),
        (
            5,
            include_str!("../../migrations/0005_project_action_packs.sql"),
        ),
    ];

    for (version, sql) in migrations {
        if *version <= current {
            continue;
        }

        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(sql)?;
        transaction.execute(
            "INSERT INTO schema_migrations (version) VALUES (?1)",
            [version],
        )?;
        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_schema_and_seeds_actions() {
        let path =
            std::env::temp_dir().join(format!("project-manager-db-test-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let database = open(&path).unwrap();
        let connection = lock(&database).unwrap();
        let actions: i64 = connection
            .query_row("SELECT COUNT(*) FROM actions", [], |row| row.get(0))
            .unwrap();
        let migrations: i64 = connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert_eq!(actions, 4);
        assert_eq!(migrations, 5);

        let (label, session_mode, shortcut): (String, String, Option<String>) = connection
            .query_row(
                "SELECT label, session_mode, shortcut FROM actions WHERE slug = 'opencode'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(label, "OpenCode");
        assert_eq!(session_mode, "latest_session");
        assert_eq!(shortcut.as_deref(), Some("4"));

        let hidden_actions: i64 = connection
            .query_row("SELECT COUNT(*) FROM project_hidden_actions", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(hidden_actions, 0);

        let project_urls: i64 = connection
            .query_row("SELECT COUNT(*) FROM project_urls", [], |row| row.get(0))
            .unwrap();
        assert_eq!(project_urls, 0);

        let project_action_packs: i64 = connection
            .query_row("SELECT COUNT(*) FROM project_action_packs", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(project_action_packs, 0);

        drop(connection);
        drop(database);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }
}
