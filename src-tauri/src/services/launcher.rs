use std::path::Path;
use std::process::Command;

use crate::error::AppError;
use crate::models::{ActionRow, EnvironmentInfo, LaunchResult, ProjectView};

use super::{environment, terminal};

pub fn render(argv: &[String], project: &ProjectView) -> Vec<String> {
    let branch = project
        .git
        .as_ref()
        .and_then(|git| git.branch.as_deref())
        .unwrap_or("");

    argv.iter()
        .map(|argument| {
            argument
                .replace("{path}", &project.path)
                .replace("{name}", &project.name)
                .replace("{branch}", branch)
                .replace("{remote}", project.remote_url.as_deref().unwrap_or(""))
                .replace("{id}", &project.id.to_string())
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

    let rendered = render(&action.argv, project);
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
    command.args(&final_argv[1..]).current_dir(&project.path);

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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::GitSummary;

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
}
