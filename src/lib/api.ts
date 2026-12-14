import { invoke } from "@tauri-apps/api/core";
import type {
  ActionSettingsInput,
  ActionView,
  EnvironmentInfo,
  LaunchResult,
  Project,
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
  setProjectHiddenActions: (projectId: number, hidden: string[]) =>
    invoke<Project>("set_project_hidden_actions", { projectId, hidden }),
  deleteProject: (id: number) => invoke<void>("delete_project", { id }),
  refreshProject: (id: number) => invoke<Project>("refresh_project", { id }),
  refreshProjects: () => invoke<Project[]>("refresh_projects"),
  listActions: () => invoke<ActionView[]>("list_actions"),
  updateActionSettings: (actions: ActionSettingsInput[]) =>
    invoke<ActionView[]>("update_action_settings", { actions }),
  launchProject: (projectId: number, actionSlug: string) =>
    invoke<LaunchResult>("launch_project", { projectId, actionSlug }),
  scanRoots: (roots: string[] | null, maxDepth: number | null) =>
    invoke<ScanSummary>("scan_roots", { roots, maxDepth }),
  getSettings: () => invoke<Record<string, string>>("get_settings"),
  updateSetting: (key: string, value: string) =>
    invoke<Record<string, string>>("update_setting", { key, value }),
  detectEnvironment: () => invoke<EnvironmentInfo>("detect_environment"),
  getEnvironment: () => invoke<EnvironmentInfo>("get_environment"),
};
