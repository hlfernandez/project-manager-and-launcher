use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::models::EnvironmentInfo;

use super::environment;

#[derive(Debug, Deserialize)]
struct SessionSummary {
    id: String,
    updated: Option<i64>,
    directory: Option<String>,
}

/// Devolve o ID da sesión máis recente de OpenCode no directorio do proxecto.
///
/// Usa o CLI público (`opencode session list`) e filtra por `directory`, para
/// non continuar unha sesión doutro proxecto.
pub fn latest_session(project_path: &str, environment: &EnvironmentInfo) -> Option<String> {
    let program = environment::resolve_command(environment, "opencode")?;

    let output = Command::new(&program)
        .args(["session", "list", "--format", "json", "--max-count", "50"])
        .current_dir(project_path)
        .env("PATH", &environment.search_path)
        .output();

    let output = match output {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            tracing::debug!(
                status = ?output.status.code(),
                stderr = %String::from_utf8_lossy(&output.stderr),
                "OpenCode non puido listar as sesións"
            );
            return None;
        }
        Err(error) => {
            tracing::debug!(%error, "OpenCode non se puido executar para listar sesións");
            return None;
        }
    };

    let latest = parse_latest_session(&output.stdout, project_path);
    match &latest {
        Some(session_id) => {
            tracing::debug!(session = %session_id, "OpenCode: continuando a sesión máis recente")
        }
        None => tracing::debug!("OpenCode: non hai sesións neste directorio; comezando unha nova"),
    }

    latest
}

fn parse_latest_session(json: &[u8], project_path: &str) -> Option<String> {
    let sessions: Vec<SessionSummary> = serde_json::from_slice(json).ok()?;
    let project = Path::new(project_path);

    sessions
        .into_iter()
        .filter(|session| {
            session
                .directory
                .as_deref()
                .is_some_and(|directory| same_directory(directory, project))
        })
        .max_by_key(|session| session.updated.unwrap_or(0))
        .map(|session| session.id)
}

fn same_directory(candidate: &str, project: &Path) -> bool {
    let candidate = Path::new(candidate);
    match (
        std::fs::canonicalize(candidate),
        std::fs::canonicalize(project),
    ) {
        (Ok(candidate), Ok(project)) => candidate == project,
        _ => candidate == project,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_the_latest_session_for_the_exact_directory() {
        let json = br#"[
            {"id":"ses_old","updated":100,"directory":"/tmp/proxecto"},
            {"id":"ses_other","updated":300,"directory":"/tmp/outro"},
            {"id":"ses_new","updated":200,"directory":"/tmp/proxecto"}
        ]"#;

        assert_eq!(
            parse_latest_session(json, "/tmp/proxecto"),
            Some("ses_new".to_string())
        );
    }

    #[test]
    fn ignores_sessions_from_other_directories() {
        let json = br#"[
            {"id":"ses_other","updated":300,"directory":"/tmp/outro"}
        ]"#;

        assert_eq!(parse_latest_session(json, "/tmp/proxecto"), None);
    }

    #[test]
    fn returns_none_for_an_empty_list_or_invalid_json() {
        assert_eq!(parse_latest_session(b"[]", "/tmp/proxecto"), None);
        assert_eq!(parse_latest_session(b"not-json", "/tmp/proxecto"), None);
    }

    #[test]
    fn queries_the_opencode_cli_in_the_project_directory() {
        use std::collections::BTreeMap;
        use std::fs;
        use std::os::unix::fs::PermissionsExt;
        use std::time::{SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("project-manager-oc-{stamp}"));
        fs::create_dir_all(&root).unwrap();
        let fake_opencode = root.join("opencode");
        fs::write(
            &fake_opencode,
            "#!/bin/sh\nprintf '[{\"id\":\"ses_test\",\"updated\":1,\"directory\":\"%s\"}]' \"$PWD\"\n",
        )
        .unwrap();
        fs::set_permissions(&fake_opencode, fs::Permissions::from_mode(0o755)).unwrap();

        let mut commands = BTreeMap::new();
        commands.insert(
            "opencode".to_string(),
            Some(fake_opencode.to_string_lossy().to_string()),
        );
        let environment = EnvironmentInfo {
            shell: "/bin/bash".to_string(),
            login_path: "/usr/bin:/bin".to_string(),
            search_path: "/usr/bin:/bin".to_string(),
            terminal: None,
            commands,
            desktop: None,
            session_type: None,
        };

        assert_eq!(
            latest_session(&root.to_string_lossy(), &environment),
            Some("ses_test".to_string())
        );

        let _ = fs::remove_dir_all(&root);
    }
}
