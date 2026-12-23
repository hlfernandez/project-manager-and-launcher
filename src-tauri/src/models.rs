use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitSummary {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: i64,
    pub behind: i64,
    pub dirty_count: i64,
    pub last_commit_at: Option<String>,
    pub last_commit_subject: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ActionRow {
    #[allow(dead_code)]
    pub id: i64,
    pub slug: String,
    pub label: String,
    pub kind: String,
    pub argv: Vec<String>,
    pub requires: Vec<String>,
    pub enabled: bool,
    pub builtin: bool,
    pub sort_order: i64,
    pub session_mode: String,
    pub shortcut: Option<String>,
    pub source: String,
    pub project_id: Option<i64>,
    pub pack_id: Option<String>,
    pub pack_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionView {
    pub slug: String,
    pub label: String,
    pub kind: String,
    pub argv: Vec<String>,
    pub requires: Vec<String>,
    pub enabled: bool,
    pub builtin: bool,
    pub sort_order: i64,
    pub session_mode: String,
    pub shortcut: Option<String>,
    pub source: String,
    pub project_id: Option<i64>,
    pub pack_id: Option<String>,
    pub pack_name: Option<String>,
    pub visible: bool,
    pub required_url_keys: Vec<String>,
    pub available: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectUrl {
    pub key: String,
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectUrlInput {
    pub key: String,
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub id: i64,
    pub path: String,
    pub display_path: String,
    pub name: String,
    pub kind: String,
    pub tech: Option<String>,
    pub remote_url: Option<String>,
    pub favorite: bool,
    pub archived: bool,
    pub notes: String,
    pub tags: Vec<String>,
    pub urls: Vec<ProjectUrl>,
    pub default_action_slug: Option<String>,
    pub exists: bool,
    pub last_opened_at: Option<String>,
    pub open_count: i64,
    pub git: Option<GitSummary>,
    pub actions: Vec<ActionView>,
    pub packs: Vec<ProjectActionPackView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectActionPackView {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub path: String,
    pub enabled: bool,
    pub error: Option<String>,
    pub action_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub pid: Option<u32>,
    pub argv: Vec<String>,
    pub opencode_session: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub found: usize,
    pub updated: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRootView {
    pub id: i64,
    pub path: String,
    pub display_path: String,
    pub max_depth: i64,
    pub enabled: bool,
    pub last_scan_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRootInput {
    pub path: String,
    pub max_depth: i64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentInfo {
    pub shell: String,
    pub login_path: String,
    pub search_path: String,
    pub terminal: Option<String>,
    pub commands: BTreeMap<String, Option<String>>,
    pub desktop: Option<String>,
    pub session_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub id: i64,
    pub name: Option<String>,
    pub notes: Option<String>,
    pub favorite: Option<bool>,
    pub archived: Option<bool>,
    pub default_action_slug: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionSettingsInput {
    pub slug: String,
    pub enabled: bool,
    pub shortcut: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionInput {
    pub slug: Option<String>,
    pub label: String,
    pub kind: String,
    pub argv: Vec<String>,
    pub requires: Vec<String>,
    pub session_mode: String,
}
