use std::path::Path;
use std::process::Command;

use crate::models::GitSummary;

fn git_output(path: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    Some(
        String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string(),
    )
}

pub fn is_git(path: &Path) -> bool {
    path.join(".git").exists()
        || git_output(path, &["rev-parse", "--is-inside-work-tree"]).as_deref() == Some("true")
}

pub fn is_bare(path: &Path) -> bool {
    git_output(path, &["rev-parse", "--is-bare-repository"]).as_deref() == Some("true")
}

pub fn remote_url(path: &Path) -> Option<String> {
    git_output(path, &["config", "--get", "remote.origin.url"]).filter(|value| !value.is_empty())
}

pub fn default_branch(path: &Path) -> Option<String> {
    if let Some(value) = git_output(
        path,
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
    ) {
        if !value.is_empty() {
            return Some(
                value
                    .strip_prefix("origin/")
                    .unwrap_or(value.as_str())
                    .to_string(),
            );
        }
    }

    git_output(path, &["symbolic-ref", "--short", "HEAD"]).filter(|value| !value.is_empty())
}

pub fn probe(path: &Path) -> GitSummary {
    let mut summary = GitSummary {
        branch: None,
        upstream: None,
        ahead: 0,
        behind: 0,
        dirty_count: 0,
        last_commit_at: None,
        last_commit_subject: None,
        error: None,
    };

    if is_bare(path) {
        summary.branch = Some("(bare)".to_string());
        return summary;
    }

    match git_output(path, &["status", "--porcelain=v2", "--branch"]) {
        Some(status) => {
            for line in status.lines() {
                if let Some(value) = line.strip_prefix("# branch.head ") {
                    summary.branch = Some(value.to_string());
                } else if let Some(value) = line.strip_prefix("# branch.upstream ") {
                    summary.upstream = Some(value.to_string());
                } else if let Some(value) = line.strip_prefix("# branch.ab ") {
                    let mut parts = value.split_whitespace();
                    if let Some(ahead) = parts.next() {
                        summary.ahead = ahead.trim_start_matches('+').parse().unwrap_or(0);
                    }
                    if let Some(behind) = parts.next() {
                        summary.behind = behind.trim_start_matches('-').parse().unwrap_or(0);
                    }
                } else if !line.starts_with('#') && !line.is_empty() {
                    summary.dirty_count += 1;
                }
            }
        }
        None => {
            summary.error = Some("non se puido ler o estado de Git".to_string());
        }
    }

    if summary.branch.as_deref() == Some("(detached)") {
        summary.branch = Some("HEAD (detached)".to_string());
    }

    summary.last_commit_at =
        git_output(path, &["log", "-1", "--no-show-signature", "--format=%cI"])
            .filter(|value| !value.is_empty());
    summary.last_commit_subject =
        git_output(path, &["log", "-1", "--no-show-signature", "--format=%s"])
            .filter(|value| !value.is_empty());

    summary
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_repo() -> std::path::PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("project-manager-git-{stamp}"));
        fs::create_dir_all(&path).unwrap();
        git(&path, &["init"]);
        git(&path, &["config", "user.email", "test@example.com"]);
        git(&path, &["config", "user.name", "Project Manager Test"]);
        path
    }

    fn git(path: &std::path::Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} fallou");
    }

    #[test]
    fn probes_branch_dirty_state_and_last_commit() {
        let repo = temp_repo();
        fs::write(repo.join("README.md"), "hola\n").unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-m", "inicial"]);

        let clean = probe(&repo);
        assert!(clean.branch.is_some());
        assert_eq!(clean.dirty_count, 0);
        assert_eq!(clean.last_commit_subject.as_deref(), Some("inicial"));

        fs::write(repo.join("README.md"), "cambio\n").unwrap();
        let dirty = probe(&repo);
        assert_eq!(dirty.dirty_count, 1);

        let _ = fs::remove_dir_all(&repo);
    }
}
