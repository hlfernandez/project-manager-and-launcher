use std::path::Path;
use std::process::Command;

use crate::error::AppError;
use crate::models::{ActionRow, EnvironmentInfo, LaunchResult, ProjectView};

use super::{environment, opencode, placeholders, terminal};

pub fn render(argv: &[String], project: &ProjectView) -> Vec<String> {
    let branch = project
        .git
        .as_ref()
        .and_then(|git| git.branch.as_deref())
        .unwrap_or("");

    argv.iter()
        .map(|argument| {
            let mut rendered = argument
                .replace("{path}", &project.path)
                .replace("{name}", &project.name)
                .replace("{branch}", branch)
                .replace("{remote}", project.remote_url.as_deref().unwrap_or(""))
                .replace("{id}", &project.id.to_string());

            for url in &project.urls {
                rendered = rendered.replace(&format!("{{url:{}}}", url.key), &url.url);
            }

            rendered
        })
        .collect()
}

pub fn launch(
    project: &ProjectView,
    action: &ActionRow,
    environment: &EnvironmentInfo,
) -> Result<LaunchResult, AppError> {
    if !Path::new(&project.path).is_dir() {
        return Err(AppError::msg("A carpeta do proxecto non existe"));
    }

    if !action.enabled {
        return Err(AppError::msg("A acción está desactivada"));
    }

    if action.kind == "terminal" && environment.terminal.is_none() {
        return Err(AppError::msg("Non se atopou un emulador de terminal"));
    }

    for required in &action.requires {
        if environment::resolve_command(environment, required).is_none() {
            return Err(AppError::msg(format!(
                "Non se atopou o binario `{required}`"
            )));
        }
    }

    for key in placeholders::required_url_keys(&action.argv) {
        if !project.urls.iter().any(|url| url.key == key) {
            return Err(AppError::msg(format!(
                "O proxecto non ten a URL `{key}`"
            )));
        }
    }

    let mut argv = action.argv.clone();
    let mut opencode_session = None;
    if action.session_mode == "latest_session" && !argv.is_empty() {
        if let Some(session_id) = opencode::latest_session(&project.path, environment) {
            // Konsole interpreta `--session` como unha opción propia cando vai
            // despois de `-e`, polo que o comando nunca chega a OpenCode.
            // `--continue` pásase correctamente e retoma a última sesión.
            argv.push("--continue".to_string());
            opencode_session = Some(session_id);
        }
    }

    let rendered = render(&argv, project);
    let mut resolved = Vec::with_capacity(rendered.len());

    for (index, argument) in rendered.iter().enumerate() {
        if index == 0 {
            let program = environment::resolve_command(environment, argument)
                .ok_or_else(|| AppError::msg(format!("Non se atopou o binario `{argument}`")))?;
            resolved.push(program);
        } else {
            resolved.push(argument.clone());
        }
    }

    let final_argv = if action.kind == "terminal" {
        terminal::wrap(environment, Path::new(&project.path), &resolved)?
    } else {
        if resolved.is_empty() {
            return Err(AppError::msg("A acción non ten ningún comando"));
        }
        resolved
    };

    if final_argv.is_empty() {
        return Err(AppError::msg("O comando final está baleiro"));
    }

    let mut command = Command::new(&final_argv[0]);
    command
        .args(&final_argv[1..])
        .current_dir(&project.path)
        .env("PATH", &environment.search_path);

    tracing::debug!(
        argv = ?final_argv,
        path = %environment.search_path,
        "lanzando proceso externo"
    );

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }

    let child = command.spawn().map_err(|error| {
        AppError::msg(format!("Non se puido lanzar `{}`: {error}", final_argv[0]))
    })?;
    let pid = child.id();

    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
    });

    Ok(LaunchResult {
        pid: Some(pid),
        argv: final_argv,
        opencode_session,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::models::{GitSummary, ProjectUrl};

    fn project() -> ProjectView {
        ProjectView {
            id: 42,
            path: "/tmp/proxecto".to_string(),
            display_path: "~/proxecto".to_string(),
            name: "proxecto".to_string(),
            kind: "git".to_string(),
            tech: Some("rust".to_string()),
            remote_url: Some("git@example.com:proxecto.git".to_string()),
            favorite: false,
            archived: false,
            notes: String::new(),
            tags: Vec::new(),
            urls: Vec::new(),
            default_action_slug: Some("opencode".to_string()),
            exists: true,
            last_opened_at: None,
            open_count: 0,
            git: Some(GitSummary {
                branch: Some("main".to_string()),
                upstream: Some("origin/main".to_string()),
                ahead: 0,
                behind: 0,
                dirty_count: 0,
                last_commit_at: None,
                last_commit_subject: None,
                error: None,
            }),
            actions: Vec::new(),
            packs: Vec::new(),
        }
    }

    #[test]
    fn replaces_all_placeholders() {
        let argv = vec![
            "code".to_string(),
            "-n".to_string(),
            "{path}".to_string(),
            "{name}".to_string(),
            "{id}".to_string(),
            "{branch}".to_string(),
            "{remote}".to_string(),
        ];

        let rendered = render(&argv, &project());

        assert_eq!(
            rendered,
            vec![
                "code",
                "-n",
                "/tmp/proxecto",
                "proxecto",
                "42",
                "main",
                "git@example.com:proxecto.git"
            ]
        );
    }

    #[test]
    fn replaces_url_placeholders() {
        let mut project = project();
        project.urls = vec![ProjectUrl {
            key: "remote".to_string(),
            label: "Remota".to_string(),
            url: "https://example.com/proxecto".to_string(),
        }];
        let argv = vec!["xdg-open".to_string(), "{url:remote}".to_string()];

        assert_eq!(
            render(&argv, &project),
            vec!["xdg-open", "https://example.com/proxecto"]
        );
    }

    #[test]
    fn child_process_receives_search_path() {
        use std::fs;
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("project-manager-launch-{stamp}"));
        fs::create_dir_all(&root).unwrap();
        let output = root.join("path.txt");

        let action = ActionRow {
            id: 1,
            slug: "test".to_string(),
            label: "test".to_string(),
            kind: "direct".to_string(),
            argv: vec![
                "/bin/sh".to_string(),
                "-c".to_string(),
                format!("printf '%s' \"$PATH\" > '{}'", output.display()),
            ],
            requires: Vec::new(),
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
            login_path: "/usr/bin:/bin".to_string(),
            search_path: "/tmp/fake-conda/bin:/usr/bin:/bin".to_string(),
            terminal: None,
            commands: BTreeMap::new(),
            desktop: None,
            session_type: None,
        };
        let mut project = project();
        project.path = root.to_string_lossy().to_string();
        project.exists = true;

        launch(&project, &action, &environment).unwrap();

        let mut path = String::new();
        for _ in 0..200 {
            if let Ok(contents) = fs::read_to_string(&output) {
                if !contents.is_empty() {
                    path = contents;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        assert!(path.contains("/tmp/fake-conda/bin"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn continues_opencode_with_continue_flag_when_sessions_exist() {
        use std::fs;
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("project-manager-continue-{stamp}"));
        fs::create_dir_all(&root).unwrap();
        let fake_opencode = root.join("opencode");
        let args_file = root.join("args.txt");
        fs::write(
            &fake_opencode,
            r#"#!/bin/sh
if [ "$1" = "session" ]; then
    printf '[{"id":"ses_test","updated":1,"directory":"%s"}]' "$PWD"
else
    printf '%s' "$*" > "$PWD/args.txt"
fi
"#,
        )
        .unwrap();
        fs::set_permissions(&fake_opencode, fs::Permissions::from_mode(0o755)).unwrap();

        let action = ActionRow {
            id: 1,
            slug: "opencode".to_string(),
            label: "OpenCode".to_string(),
            kind: "direct".to_string(),
            argv: vec!["opencode".to_string()],
            requires: Vec::new(),
            enabled: true,
            builtin: true,
            sort_order: 0,
            session_mode: "latest_session".to_string(),
            shortcut: None,
            source: "custom".to_string(),
            project_id: None,
            pack_id: None,
            pack_name: None,
        };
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
        let mut project = project();
        project.path = root.to_string_lossy().to_string();
        project.exists = true;

        let result = launch(&project, &action, &environment).unwrap();
        assert_eq!(result.opencode_session.as_deref(), Some("ses_test"));

        let mut args = String::new();
        for _ in 0..200 {
            if let Ok(contents) = fs::read_to_string(&args_file) {
                if !contents.is_empty() {
                    args = contents;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        assert_eq!(args, "--continue");
        let _ = fs::remove_dir_all(&root);
    }
}
