import { invoke } from "@tauri-apps/api/core";
import type {
  ActionInput,
  ActionSettingsInput,
  ActionView,
  EnvironmentInfo,
  LaunchResult,
  Project,
  ProjectUrl,
  ScanRootInput,
  ScanRootView,
  ScanSummary,
  UpdateProjectInput,
} from "./types";

export const api = {
  listProjects: () => invoke<Project[]>("list_projects"),
  getProject: (id: number) => invoke<Project>("get_project", { id }),
  addProject: (path: string) => invoke<Project>("add_project", { path }),
  updateProject: (input: UpdateProjectInput) =>
    invoke<Project>("update_project", { input }),
  archiveProject: (id: number, archived: boolean) =>
    invoke<Project>("archive_project", { id, archived }),
  setProjectTags: (id: number, tags: string[]) =>
    invoke<Project>("set_project_tags", { id, tags }),
  setProjectUrls: (projectId: number, urls: ProjectUrl[]) =>
    invoke<Project>("set_project_urls", { projectId, urls }),
  setProjectHiddenActions: (projectId: number, hidden: string[]) =>
    invoke<Project>("set_project_hidden_actions", { projectId, hidden }),
  deleteProject: (id: number) => invoke<void>("delete_project", { id }),
  refreshProject: (id: number) => invoke<Project>("refresh_project", { id }),
  refreshProjects: () => invoke<Project[]>("refresh_projects"),
  listActions: () => invoke<ActionView[]>("list_actions"),
  updateActionSettings: (actions: ActionSettingsInput[]) =>
    invoke<ActionView[]>("update_action_settings", { actions }),
  upsertAction: (input: ActionInput) => invoke<ActionView[]>("upsert_action", { input }),
  deleteAction: (slug: string) => invoke<ActionView[]>("delete_action", { slug }),
  resetAction: (slug: string) => invoke<ActionView[]>("reset_action", { slug }),
  reloadProjectActionPacks: () => invoke<string[]>("reload_project_action_packs"),
  setProjectActionPackEnabled: (packId: string, enabled: boolean) =>
    invoke<Project>("set_project_action_pack_enabled", { packId, enabled }),
  launchProject: (projectId: number, actionSlug: string) =>
    invoke<LaunchResult>("launch_project", { projectId, actionSlug }),
  scanRoots: (roots: string[] | null, maxDepth: number | null) =>
    invoke<ScanSummary>("scan_roots", { roots, maxDepth }),
  listScanRoots: () => invoke<ScanRootView[]>("list_scan_roots"),
  setScanRoots: (roots: ScanRootInput[]) =>
    invoke<ScanRootView[]>("set_scan_roots", { roots }),
  getSettings: () => invoke<Record<string, string>>("get_settings"),
  updateSetting: (key: string, value: string) =>
    invoke<Record<string, string>>("update_setting", { key, value }),
  detectEnvironment: () => invoke<EnvironmentInfo>("detect_environment"),
  getEnvironment: () => invoke<EnvironmentInfo>("get_environment"),
};
