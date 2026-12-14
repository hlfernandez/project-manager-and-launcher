export type ProjectKind = "git" | "git-bare" | "folder";

export interface GitSummary {
  branch: string | null;
  upstream: string | null;
  ahead: number;
  behind: number;
  dirtyCount: number;
  lastCommitAt: string | null;
  lastCommitSubject: string | null;
  error: string | null;
}

export interface ActionView {
  slug: string;
  label: string;
  kind: "direct" | "terminal";
  argv: string[];
  requires: string[];
  enabled: boolean;
  builtin: boolean;
  sortOrder: number;
  sessionMode: "none" | "latest_session";
  shortcut: string | null;
  visible: boolean;
  available: boolean;
  reason: string | null;
}

export interface ActionSettingsInput {
  slug: string;
  enabled: boolean;
  shortcut: string | null;
}

export interface Project {
  id: number;
  path: string;
  displayPath: string;
  name: string;
  kind: ProjectKind;
  tech: string | null;
  remoteUrl: string | null;
  favorite: boolean;
  archived: boolean;
  notes: string;
  tags: string[];
  defaultActionSlug: string | null;
  exists: boolean;
  lastOpenedAt: string | null;
  openCount: number;
  git: GitSummary | null;
  actions: ActionView[];
}

export interface LaunchResult {
  pid: number | null;
  argv: string[];
  opencodeSession: string | null;
}

export interface ScanSummary {
  found: number;
  updated: number;
  skipped: number;
  errors: string[];
}

export interface EnvironmentInfo {
  shell: string;
  loginPath: string;
  searchPath: string;
  terminal: string | null;
  commands: Record<string, string | null>;
  desktop: string | null;
  sessionType: string | null;
}

export interface UpdateProjectInput {
  id: number;
  name?: string;
  notes?: string;
  favorite?: boolean;
  archived?: boolean;
  defaultActionSlug?: string;
}

export interface AppError {
  code: string;
  message: string;
}
