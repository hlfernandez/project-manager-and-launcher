use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::models::GitSummary;

use super::git;

const SKIP_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    "vendor",
    ".venv",
    "venv",
    "env",
    "__pycache__",
    ".cache",
    ".local",
    ".cargo",
    ".rustup",
    ".gradle",
    ".idea",
    ".vscode",
    "snap",
];

const MARKERS: &[&str] = &[
    "pyproject.toml",
    "setup.py",
    "package.json",
    "Cargo.toml",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "Gemfile",
    "flake.nix",
];

pub struct Detected {
    pub kind: String,
    pub tech: Option<String>,
    pub remote_url: Option<String>,
    pub default_branch: Option<String>,
    pub git: Option<GitSummary>,
}

pub fn inspect(path: &Path) -> Detected {
    let has_git = git::is_git(path);
    let bare = has_git && git::is_bare(path);
    let kind = if bare {
        "git-bare"
    } else if has_git {
        "git"
    } else {
        "folder"
    };

    Detected {
        kind: kind.to_string(),
        tech: detect_tech(path),
        remote_url: if has_git { git::remote_url(path) } else { None },
        default_branch: if has_git {
            git::default_branch(path)
        } else {
            None
        },
        git: if has_git {
            Some(git::probe(path))
        } else {
            None
        },
    }
}

pub fn is_project_dir(path: &Path) -> bool {
    path.join(".git").exists()
        || MARKERS.iter().any(|marker| path.join(marker).exists())
        || has_extension(path, "csproj")
        || has_extension(path, "sln")
}

pub fn scan(root: &Path, max_depth: usize) -> (Vec<PathBuf>, usize, Vec<String>) {
    let mut found = Vec::new();
    let mut skipped = 0usize;
    let mut errors = Vec::new();

    if is_project_dir(root) {
        found.push(root.to_path_buf());
        return (found, skipped, errors);
    }

    let mut entries = WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }

            let name = entry.file_name().to_string_lossy();
            !name.starts_with('.') && !SKIP_DIRS.iter().any(|skip| *skip == name.as_ref())
        });

    while let Some(entry) = entries.next() {
        match entry {
            Ok(entry) => {
                if entry.depth() == 0 || !entry.file_type().is_dir() {
                    continue;
                }

                if is_project_dir(entry.path()) {
                    found.push(entry.path().to_path_buf());
                    entries.skip_current_dir();
                } else {
                    skipped += 1;
                }
            }
            Err(error) => errors.push(error.to_string()),
        }
    }

    found.sort();
    found.dedup();
    (found, skipped, errors)
}

fn detect_tech(path: &Path) -> Option<String> {
    let tech = if path.join("Cargo.toml").exists() {
        "rust"
    } else if path.join("go.mod").exists() {
        "go"
    } else if path.join("pyproject.toml").exists() || path.join("setup.py").exists() {
        "python"
    } else if path.join("package.json").exists() {
        if path.join("tsconfig.json").exists() {
            "typescript"
        } else {
            "node"
        }
    } else if path.join("pom.xml").exists()
        || path.join("build.gradle").exists()
        || path.join("build.gradle.kts").exists()
    {
        "java"
    } else if path.join("composer.json").exists() {
        "php"
    } else if path.join("Gemfile").exists() {
        "ruby"
    } else if path.join("flake.nix").exists() {
        "nix"
    } else if has_extension(path, "csproj") || has_extension(path, "sln") {
        "dotnet"
    } else {
        return None;
    };

    Some(tech.to_string())
}

fn has_extension(path: &Path, extension: &str) -> bool {
    std::fs::read_dir(path)
        .ok()
        .map(|entries| {
            entries.flatten().any(|entry| {
                entry.path().extension().and_then(|value| value.to_str()) == Some(extension)
            })
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("project-manager-{name}-{stamp}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn finds_projects_and_skips_dependency_directories() {
        let root = temp_dir("scan");
        let app = root.join("app");
        let dependency = root.join("node_modules").join("paquete");
        fs::create_dir_all(&app).unwrap();
        fs::create_dir_all(&dependency).unwrap();
        fs::write(app.join("pyproject.toml"), "").unwrap();
        fs::write(dependency.join("package.json"), "{}").unwrap();

        let (found, _, errors) = scan(&root, 4);

        assert!(errors.is_empty());
        assert_eq!(found, vec![app]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_technology_by_marker() {
        let root = temp_dir("tech");
        fs::write(root.join("Cargo.toml"), "").unwrap();
        assert_eq!(detect_tech(&root).as_deref(), Some("rust"));

        fs::remove_file(root.join("Cargo.toml")).unwrap();
        fs::write(root.join("pyproject.toml"), "").unwrap();
        assert_eq!(detect_tech(&root).as_deref(), Some("python"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_plain_directories() {
        let root = temp_dir("plain");
        let child = root.join("documentos");
        fs::create_dir_all(&child).unwrap();
        assert!(!is_project_dir(&child));
        let _ = fs::remove_dir_all(&root);
    }
}
