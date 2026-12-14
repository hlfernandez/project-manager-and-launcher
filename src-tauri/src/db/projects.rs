use std::collections::HashSet;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::AppError;
use crate::models::{ActionView, GitSummary, ProjectView};

const SELECT_PROJECTS: &str = "SELECT id, path, name, kind, tech, remote_url, favorite, archived,
        notes, default_action_slug, last_opened_at, open_count
     FROM projects";

fn map_row(row: &Row<'_>) -> rusqlite::Result<ProjectView> {
    Ok(ProjectView {
        id: row.get(0)?,
        path: row.get(1)?,
        display_path: String::new(),
        name: row.get(2)?,
        kind: row.get(3)?,
        tech: row.get(4)?,
        remote_url: row.get(5)?,
        favorite: row.get::<_, i64>(6)? != 0,
        archived: row.get::<_, i64>(7)? != 0,
        notes: row.get(8)?,
        default_action_slug: row.get(9)?,
        exists: false,
        last_opened_at: row.get(10)?,
        open_count: row.get(11)?,
        tags: Vec::new(),
        git: None,
        actions: Vec::new(),
    })
}

pub fn list(connection: &Connection, actions: &[ActionView]) -> Result<Vec<ProjectView>, AppError> {
    let sql = format!(
        "{SELECT_PROJECTS}
         ORDER BY archived ASC, favorite DESC, COALESCE(last_opened_at, '') DESC,
                  name COLLATE NOCASE ASC"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;

    let mut projects = Vec::new();
    for row in rows {
        projects.push(row?);
    }
    drop(statement);

    for project in &mut projects {
        hydrate(connection, project, actions)?;
    }

    Ok(projects)
}

pub fn get(
    connection: &Connection,
    id: i64,
    actions: &[ActionView],
) -> Result<ProjectView, AppError> {
    let sql = format!("{SELECT_PROJECTS} WHERE id = ?1");
    let mut project = connection
        .query_row(&sql, [id], map_row)
        .optional()?
        .ok_or_else(|| AppError::msg("Proxecto non atopado"))?;

    hydrate(connection, &mut project, actions)?;
    Ok(project)
}

pub fn find_by_path(connection: &Connection, path: &str) -> Result<Option<i64>, AppError> {
    connection
        .query_row("SELECT id FROM projects WHERE path = ?1", [path], |row| {
            row.get(0)
        })
        .optional()
        .map_err(AppError::from)
}

pub fn insert(
    connection: &Connection,
    path: &str,
    name: &str,
    kind: &str,
    tech: Option<&str>,
    remote_url: Option<&str>,
    default_branch: Option<&str>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO projects
            (path, name, kind, tech, remote_url, default_branch, last_seen_at)
         VALUES
            (?1, ?2, ?3, ?4, ?5, ?6, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        params![path, name, kind, tech, remote_url, default_branch],
    )?;

    Ok(connection.last_insert_rowid())
}

#[allow(clippy::too_many_arguments)]
pub fn update_metadata(
    connection: &Connection,
    id: i64,
    name: &str,
    notes: &str,
    favorite: bool,
    archived: bool,
    default_action_slug: Option<&str>,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE projects
         SET name = ?1,
             notes = ?2,
             favorite = ?3,
             archived = ?4,
             default_action_slug = ?5,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?6",
        params![
            name,
            notes,
            favorite as i64,
            archived as i64,
            default_action_slug,
            id
        ],
    )?;

    if changed == 0 {
        return Err(AppError::msg("Proxecto non atopado"));
    }

    Ok(())
}

pub fn set_tags(connection: &Connection, id: i64, tags: &[String]) -> Result<(), AppError> {
    let transaction = connection.unchecked_transaction()?;
    transaction.execute("DELETE FROM project_tags WHERE project_id = ?1", [id])?;

    for tag in tags {
        let tag = tag.trim();
        if tag.is_empty() {
            continue;
        }

        transaction.execute(
            "INSERT INTO tags (name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
            [tag],
        )?;
        let tag_id: i64 =
            transaction.query_row("SELECT id FROM tags WHERE name = ?1", [tag], |row| {
                row.get(0)
            })?;
        transaction.execute(
            "INSERT OR IGNORE INTO project_tags (project_id, tag_id) VALUES (?1, ?2)",
            params![id, tag_id],
        )?;
    }

    transaction.execute(
        "DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM project_tags)",
        [],
    )?;
    transaction.commit()?;

    Ok(())
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM projects WHERE id = ?1", [id])?;
    Ok(())
}

pub fn update_detected(
    connection: &Connection,
    id: i64,
    kind: &str,
    tech: Option<&str>,
    remote_url: Option<&str>,
    default_branch: Option<&str>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE projects
         SET kind = ?1,
             tech = ?2,
             remote_url = ?3,
             default_branch = ?4,
             last_seen_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?5",
        params![kind, tech, remote_url, default_branch, id],
    )?;
    Ok(())
}

pub fn upsert_git(
    connection: &Connection,
    project_id: i64,
    git: &GitSummary,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO git_cache
            (project_id, branch, upstream, ahead, behind, dirty_count,
             last_commit_at, last_commit_subject, probed_at, error)
         VALUES
            (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
             strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), ?9)
         ON CONFLICT(project_id) DO UPDATE SET
            branch = excluded.branch,
            upstream = excluded.upstream,
            ahead = excluded.ahead,
            behind = excluded.behind,
            dirty_count = excluded.dirty_count,
            last_commit_at = excluded.last_commit_at,
            last_commit_subject = excluded.last_commit_subject,
            probed_at = excluded.probed_at,
            error = excluded.error",
        params![
            project_id,
            git.branch.as_deref(),
            git.upstream.as_deref(),
            git.ahead,
            git.behind,
            git.dirty_count,
            git.last_commit_at.as_deref(),
            git.last_commit_subject.as_deref(),
            git.error.as_deref()
        ],
    )?;
    Ok(())
}

pub fn clear_git(connection: &Connection, project_id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM git_cache WHERE project_id = ?1", [project_id])?;
    Ok(())
}

pub fn git_targets(connection: &Connection) -> Result<Vec<(i64, String)>, AppError> {
    let mut statement =
        connection.prepare("SELECT id, path FROM projects WHERE kind <> 'folder' ORDER BY id")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut targets = Vec::new();
    for row in rows {
        targets.push(row?);
    }
    Ok(targets)
}

pub fn touch_opened(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE projects
         SET last_opened_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
             open_count = open_count + 1,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

pub fn log_launch(
    connection: &Connection,
    project_id: i64,
    action_slug: &str,
    ok: bool,
    error: Option<&str>,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO launch_events (project_id, action_slug, ok, error)
         VALUES (?1, ?2, ?3, ?4)",
        params![project_id, action_slug, ok as i64, error],
    )?;

    connection.execute(
        "DELETE FROM launch_events
         WHERE id NOT IN (SELECT id FROM launch_events ORDER BY id DESC LIMIT 5000)",
        [],
    )?;

    Ok(())
}

fn hydrate(
    connection: &Connection,
    project: &mut ProjectView,
    actions: &[ActionView],
) -> Result<(), AppError> {
    project.display_path = display_path(&project.path);
    project.exists = Path::new(&project.path).is_dir();
    project.tags = tags_for(connection, project.id)?;
    project.git = git_for(connection, project.id)?;

    let hidden = hidden_actions_for(connection, project.id)?;
    project.actions = actions
        .iter()
        .cloned()
        .map(|mut action| {
            action.visible = action.enabled && !hidden.contains(&action.slug);
            action
        })
        .collect();
    Ok(())
}

fn hidden_actions_for(
    connection: &Connection,
    project_id: i64,
) -> Result<HashSet<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT action_slug
         FROM project_hidden_actions
         WHERE project_id = ?1",
    )?;
    let rows = statement.query_map([project_id], |row| row.get::<_, String>(0))?;

    let mut hidden = HashSet::new();
    for row in rows {
        hidden.insert(row?);
    }
    Ok(hidden)
}

pub fn set_hidden_actions(
    connection: &Connection,
    project_id: i64,
    hidden: &[String],
) -> Result<(), AppError> {
    let transaction = connection.unchecked_transaction()?;
    transaction.execute(
        "DELETE FROM project_hidden_actions WHERE project_id = ?1",
        [project_id],
    )?;

    for slug in hidden {
        transaction.execute(
            "INSERT OR IGNORE INTO project_hidden_actions (project_id, action_slug)
             VALUES (?1, ?2)",
            params![project_id, slug],
        )?;
    }

    transaction.commit()?;
    Ok(())
}

fn tags_for(connection: &Connection, project_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT t.name
         FROM tags t
         JOIN project_tags pt ON pt.tag_id = t.id
         WHERE pt.project_id = ?1
         ORDER BY t.name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([project_id], |row| row.get::<_, String>(0))?;

    let mut tags = Vec::new();
    for row in rows {
        tags.push(row?);
    }
    Ok(tags)
}

fn git_for(connection: &Connection, project_id: i64) -> Result<Option<GitSummary>, AppError> {
    connection
        .query_row(
            "SELECT branch, upstream, ahead, behind, dirty_count,
                    last_commit_at, last_commit_subject, error
             FROM git_cache
             WHERE project_id = ?1",
            [project_id],
            |row| {
                Ok(GitSummary {
                    branch: row.get(0)?,
                    upstream: row.get(1)?,
                    ahead: row.get(2)?,
                    behind: row.get(3)?,
                    dirty_count: row.get(4)?,
                    last_commit_at: row.get(5)?,
                    last_commit_subject: row.get(6)?,
                    error: row.get(7)?,
                })
            },
        )
        .optional()
        .map_err(AppError::from)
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
