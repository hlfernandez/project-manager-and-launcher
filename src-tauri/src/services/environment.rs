use std::collections::{BTreeMap, HashSet};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::models::EnvironmentInfo;

const KNOWN_COMMANDS: &[&str] = &[
    "code",
    "dolphin",
    "opencode",
    "git",
    "konsole",
    "alacritty",
    "kitty",
    "wezterm",
    "foot",
    "xterm",
    "gnome-terminal",
];

pub fn detect() -> EnvironmentInfo {
    let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    let login_path = login_path(&shell);
    let search_path = build_search_path(&login_path);
    let desktop = env::var("XDG_CURRENT_DESKTOP").ok();
    let session_type = env::var("XDG_SESSION_TYPE").ok();
    let terminal = detect_terminal(&search_path, desktop.as_deref());

    tracing::debug!(search_path = %search_path, "PATH de busca de comandos");

    let mut commands = BTreeMap::new();
    for name in KNOWN_COMMANDS {
        let resolved =
            resolve_raw(name, &search_path).map(|path| path.to_string_lossy().to_string());
        if *name == "opencode" {
            match &resolved {
                Some(path) => tracing::debug!(path = %path, "opencode atopado"),
                None => tracing::warn!("opencode non atopado no PATH de busca"),
            }
        }
        commands.insert((*name).to_string(), resolved);
    }

    if let Some(name) = &terminal {
        let resolved =
            resolve_raw(name, &search_path).map(|path| path.to_string_lossy().to_string());
        commands.insert("terminal".to_string(), resolved.clone());
        commands.insert(name.clone(), resolved);
    }

    EnvironmentInfo {
        shell,
        login_path,
        search_path,
        terminal,
        commands,
        desktop,
        session_type,
    }
}

pub fn resolve_command(environment: &EnvironmentInfo, name: &str) -> Option<String> {
    if let Some(Some(path)) = environment.commands.get(name) {
        return Some(path.clone());
    }

    resolve_raw(name, &environment.search_path).map(|path| path.to_string_lossy().to_string())
}

fn login_path(shell: &str) -> String {
    let output = Command::new(shell)
        .args(["-lc", "printf %s \"$PATH\""])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if path.is_empty() {
                env::var("PATH").unwrap_or_default()
            } else {
                path
            }
        }
        _ => env::var("PATH").unwrap_or_default(),
    }
}

/// Constrúe o PATH que usa o lanzador. Non abonda co PATH do shell de login:
/// os binarios instalados polo usuario en `~/.opencode/bin`, `~/.local/bin`,
/// etc. poden non estar nun shell non interactivo.
fn build_search_path(login_path: &str) -> String {
    let process_path = env::var("PATH").unwrap_or_default();
    let home = env::var("HOME").ok();

    let mut entries = Vec::new();

    for path in [login_path, process_path.as_str()] {
        for entry in path.split(':') {
            entries.push(entry.to_string());
        }
    }

    if let Some(home) = home.as_deref() {
        for relative in [
            ".local/bin",
            ".opencode/bin",
            ".cargo/bin",
            ".bun/bin",
            "bin",
        ] {
            entries.push(format!("{home}/{relative}"));
        }

        // Conda/Miniforge/Mamba instalados no home do usuario. Só se engaden
        // se existen, para non encher o PATH de VS Code con rutas mortas.
        for base in ["miniconda3", "anaconda3", "miniforge3", "mambaforge"] {
            for subdirectory in ["bin", "condabin"] {
                let candidate = format!("{home}/{base}/{subdirectory}");
                if Path::new(&candidate).is_dir() {
                    entries.push(candidate);
                }
            }
        }
    }

    if let Ok(prefix) = env::var("CONDA_PREFIX") {
        for subdirectory in ["bin", "condabin"] {
            let candidate = format!("{prefix}/{subdirectory}");
            if Path::new(&candidate).is_dir() {
                entries.push(candidate);
            }
        }
    }

    for candidate in ["/opt/conda/bin", "/opt/conda/condabin"] {
        if Path::new(candidate).is_dir() {
            entries.push(candidate.to_string());
        }
    }

    for entry in [
        "/usr/local/bin",
        "/usr/local/sbin",
        "/usr/bin",
        "/usr/sbin",
        "/bin",
        "/sbin",
        "/snap/bin",
    ] {
        entries.push(entry.to_string());
    }

    let mut seen = HashSet::new();
    entries
        .into_iter()
        .filter(|entry| !entry.is_empty())
        .filter(|entry| seen.insert(entry.clone()))
        .collect::<Vec<_>>()
        .join(":")
}

fn detect_terminal(search_path: &str, desktop: Option<&str>) -> Option<String> {
    if let Ok(value) = env::var("TERMINAL") {
        let name = Path::new(&value)
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or(value.as_str())
            .to_string();

        if resolve_raw(&value, search_path).is_some() || resolve_raw(&name, search_path).is_some() {
            return Some(name);
        }
    }

    let kde = desktop
        .map(|value| value.to_ascii_lowercase().contains("kde"))
        .unwrap_or(false);

    let candidates: &[&str] = if kde {
        &[
            "konsole",
            "alacritty",
            "kitty",
            "wezterm",
            "foot",
            "xterm",
            "gnome-terminal",
        ]
    } else {
        &[
            "alacritty",
            "kitty",
            "wezterm",
            "foot",
            "konsole",
            "xterm",
            "gnome-terminal",
        ]
    };

    candidates
        .iter()
        .find(|name| resolve_raw(name, search_path).is_some())
        .map(|name| (*name).to_string())
}

fn resolve_raw(name: &str, search_path: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if candidate.is_absolute() {
        return candidate.is_file().then(|| candidate.to_path_buf());
    }

    which::which_in(
        name,
        Some(search_path),
        env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_path_includes_user_bin_directories() {
        let path = build_search_path("/usr/local/bin:/usr/bin:/bin");

        assert!(path.contains(".local/bin"));
        assert!(path.contains(".opencode/bin"));
        assert!(path.contains(".cargo/bin"));
        assert!(path.contains("/usr/bin"));
    }

    #[test]
    fn search_path_deduplicates_entries() {
        let path = build_search_path("/usr/bin:/usr/bin:/bin:/bin");
        let entries: Vec<&str> = path.split(':').collect();
        let unique: HashSet<&str> = entries.iter().copied().collect();

        assert_eq!(entries.len(), unique.len());
    }

    #[test]
    fn search_path_includes_existing_conda_directories() {
        let path = build_search_path("/usr/bin:/bin");
        if let Ok(home) = env::var("HOME") {
            let conda = format!("{home}/miniconda3/condabin");
            if Path::new(&conda).is_dir() {
                assert!(path.contains(&conda));
            }
        }
    }

    #[test]
    fn absolute_command_path_is_accepted_only_if_it_exists() {
        assert!(resolve_raw("/bin/sh", "/usr/bin").is_some());
        assert!(resolve_raw("/bin/definitely-not-a-real-binary", "/usr/bin").is_none());
    }
}
