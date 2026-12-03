use std::path::Path;

use crate::error::AppError;
use crate::models::EnvironmentInfo;

use super::environment;

pub fn wrap(
    environment: &EnvironmentInfo,
    cwd: &Path,
    command: &[String],
) -> Result<Vec<String>, AppError> {
    let terminal_name = environment
        .terminal
        .as_deref()
        .ok_or_else(|| AppError::msg("Non se atopou ningún emulador de terminal"))?;

    let program = environment::resolve_command(environment, terminal_name)
        .ok_or_else(|| AppError::msg(format!("Non se atopou o terminal `{terminal_name}`")))?;

    let base = Path::new(terminal_name)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(terminal_name);

    let cwd = cwd.to_string_lossy().to_string();
    let mut argv = vec![program];
    let has_command = !command.is_empty();

    match base {
        "konsole" => {
            argv.push("--workdir".to_string());
            argv.push(cwd);
            if has_command {
                argv.push("-e".to_string());
                argv.extend(command.iter().cloned());
            }
        }
        "alacritty" => {
            argv.push("--working-directory".to_string());
            argv.push(cwd);
            if has_command {
                argv.push("-e".to_string());
                argv.extend(command.iter().cloned());
            }
        }
        "kitty" => {
            argv.push("--directory".to_string());
            argv.push(cwd);
            argv.extend(command.iter().cloned());
        }
        "wezterm" => {
            argv.push("start".to_string());
            argv.push("--cwd".to_string());
            argv.push(cwd);
            if has_command {
                argv.push("--".to_string());
                argv.extend(command.iter().cloned());
            }
        }
        "foot" => {
            argv.push("--working-directory".to_string());
            argv.push(cwd);
            argv.extend(command.iter().cloned());
        }
        "xterm" => {
            argv.push("-cd".to_string());
            argv.push(cwd);
            if has_command {
                argv.push("-e".to_string());
                argv.extend(command.iter().cloned());
            }
        }
        "gnome-terminal" => {
            argv.push(format!("--working-directory={cwd}"));
            if has_command {
                argv.push("--".to_string());
                argv.extend(command.iter().cloned());
            }
        }
        other => {
            return Err(AppError::msg(format!(
                "Emulador de terminal non soportado: `{other}`"
            )));
        }
    }

    Ok(argv)
}
