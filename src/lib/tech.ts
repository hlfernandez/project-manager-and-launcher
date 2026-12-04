import type { ProjectKind } from "./types";
import { t } from "./i18n/index.svelte";

const TECH_LABELS: Record<string, string> = {
  python: "Python",
  rust: "Rust",
  node: "Node",
  typescript: "TypeScript",
  go: "Go",
  java: "Java",
  dotnet: ".NET",
  php: "PHP",
  ruby: "Ruby",
  nix: "Nix",
};

const TECH_BADGES: Record<string, string> = {
  python: "PY",
  rust: "RS",
  node: "JS",
  typescript: "TS",
  go: "GO",
  java: "JV",
  dotnet: ".NET",
  php: "PHP",
  ruby: "RB",
  nix: "NIX",
  git: "GIT",
  dir: "DIR",
  folder: "DIR",
};

function techKey(tech: string | null, kind: ProjectKind): string {
  return tech?.trim().toLocaleLowerCase() || (kind === "folder" ? "dir" : "git");
}

export function techLabel(tech: string | null, kind: ProjectKind): string {
  const key = techKey(tech, kind);
  if (key === "dir" || key === "folder") return t("tech.folder");
  if (key === "git") return t("tech.git");
  return TECH_LABELS[key] ?? key;
}

export function techBadge(tech: string | null, kind: ProjectKind): string {
  const key = techKey(tech, kind);
  return TECH_BADGES[key] ?? key.slice(0, 4).toUpperCase();
}
