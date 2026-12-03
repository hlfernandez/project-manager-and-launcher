use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::AppError;

pub fn ensure_default(connection: &Connection, path: &Path) -> Result<(), AppError> {
    let count: i64 =
        connection.query_row("SELECT COUNT(*) FROM scan_roots", [], |row| row.get(0))?;
    if count > 0 {
        return Ok(());
    }

    connection.execute(
        "INSERT OR IGNORE INTO scan_roots (path, max_depth) VALUES (?1, 3)",
        [path.to_string_lossy().to_string()],
    )?;

    Ok(())
}

pub fn list_enabled(connection: &Connection) -> Result<Vec<PathBuf>, AppError> {
    let mut statement =
        connection.prepare("SELECT path FROM scan_roots WHERE enabled = 1 ORDER BY path")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    let mut roots = Vec::new();
    for row in rows {
        roots.push(PathBuf::from(row?));
    }

    Ok(roots)
}
