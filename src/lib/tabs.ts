import type { Project } from "./types";
import type { MessageKey } from "./i18n/gl";
import { currentLocale } from "./i18n/index.svelte";
import { isRecent, normalize } from "./utils";

export type FixedTabId =
  | "all"
  | "favorites"
  | "recent"
  | "git"
  | "folders"
  | "dirty"
  | "missing"
  | "archived";

export type TagMatch = "any" | "all";

export interface CustomTab {
  id: string;
  label: string;
  tags: string[];
  match: TagMatch;
}

export interface TabsConfig {
  hidden: FixedTabId[];
  order: FixedTabId[];
  custom: CustomTab[];
}

export interface TabDefinition {
  id: string;
  label?: string;
  labelKey?: MessageKey;
  custom: boolean;
  tags?: string[];
  match?: TagMatch;
}

interface FixedTabDefinition {
  id: FixedTabId;
  labelKey: MessageKey;
}

export const FIXED_TABS: FixedTabDefinition[] = [
  { id: "all", labelKey: "tabs.all" },
  { id: "favorites", labelKey: "tabs.favorites" },
  { id: "recent", labelKey: "tabs.recent" },
  { id: "git", labelKey: "tabs.git" },
  { id: "folders", labelKey: "tabs.folders" },
  { id: "dirty", labelKey: "tabs.dirty" },
  { id: "missing", labelKey: "tabs.missing" },
  { id: "archived", labelKey: "tabs.archived" },
];

export const DEFAULT_ORDER: FixedTabId[] = FIXED_TABS.map((tab) => tab.id);

export const DEFAULT_TABS: TabsConfig = {
  hidden: [],
  order: DEFAULT_ORDER,
  custom: [],
};

export const TABS_SETTINGS_KEYS = {
  hidden: "ui.tabs.hidden",
  order: "ui.tabs.order",
  custom: "ui.tabs.custom",
} as const;

const FIXED_IDS = new Set<string>(FIXED_TABS.map((tab) => tab.id));

export function isFixedTabId(value: unknown): value is FixedTabId {
  return typeof value === "string" && FIXED_IDS.has(value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function asStringArray(value: unknown): string[] {
  return Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : [];
}

function parseJson(value: string | undefined): unknown {
  if (!value) return null;
  try {
    return JSON.parse(value) as unknown;
  } catch {
    return null;
  }
}

export function normalizeTags(tags: unknown): string[] {
  const seen = new Set<string>();
  const result: string[] = [];
  for (const raw of asStringArray(tags)) {
    const tag = raw.trim();
    const key = normalize(tag);
    if (!tag || seen.has(key)) continue;
    seen.add(key);
    result.push(tag);
  }
  return result;
}

export function normalizeTabsConfig(input: {
  hidden?: unknown;
  order?: unknown;
  custom?: unknown;
}): TabsConfig {
  const hidden: FixedTabId[] = [];
  for (const raw of asStringArray(input.hidden)) {
    if (!isFixedTabId(raw) || raw === "all" || hidden.includes(raw)) continue;
    hidden.push(raw);
  }

  const order: FixedTabId[] = ["all"];
  for (const raw of asStringArray(input.order)) {
    if (!isFixedTabId(raw) || order.includes(raw)) continue;
    order.push(raw);
  }
  for (const tab of FIXED_TABS) {
    if (!order.includes(tab.id)) order.push(tab.id);
  }

  const custom: CustomTab[] = [];
  const ids = new Set<string>();
  for (const entry of Array.isArray(input.custom) ? input.custom : []) {
    if (!isRecord(entry)) continue;
    const id = typeof entry.id === "string" ? entry.id.trim() : "";
    const label = typeof entry.label === "string" ? entry.label.trim() : "";
    const tags = normalizeTags(entry.tags);
    if (!id || !label || tags.length === 0 || ids.has(id)) continue;
    ids.add(id);
    custom.push({
      id,
      label,
      tags,
      match: entry.match === "all" ? "all" : "any",
    });
  }

  return { hidden, order, custom };
}

export function parseTabsConfig(settings: Record<string, string>): TabsConfig {
  return normalizeTabsConfig({
    hidden: parseJson(settings[TABS_SETTINGS_KEYS.hidden]),
    order: parseJson(settings[TABS_SETTINGS_KEYS.order]),
    custom: parseJson(settings[TABS_SETTINGS_KEYS.custom]),
  });
}

export function serializeTabsConfig(config: TabsConfig): Record<string, string> {
  return {
    [TABS_SETTINGS_KEYS.hidden]: JSON.stringify(config.hidden),
    [TABS_SETTINGS_KEYS.order]: JSON.stringify(config.order),
    [TABS_SETTINGS_KEYS.custom]: JSON.stringify(config.custom),
  };
}

export function orderedFixedTabs(config: TabsConfig): FixedTabDefinition[] {
  const byId = new Map(FIXED_TABS.map((tab) => [tab.id, tab]));
  return config.order
    .filter((id): id is FixedTabId => isFixedTabId(id) && !config.hidden.includes(id))
    .map((id) => byId.get(id))
    .filter((tab): tab is FixedTabDefinition => tab !== undefined);
}

export function visibleTabs(config: TabsConfig): TabDefinition[] {
  return [
    ...orderedFixedTabs(config).map((tab) => ({
      id: tab.id,
      labelKey: tab.labelKey,
      custom: false,
    })),
    ...config.custom.map((tab) => ({
      id: tab.id,
      label: tab.label,
      custom: true,
      tags: tab.tags,
      match: tab.match,
    })),
  ];
}

function matchesCustomTags(project: Project, tab: CustomTab): boolean {
  if (tab.tags.length === 0) return false;
  const projectTags = new Set(project.tags.map((tag) => normalize(tag)));
  const test = (tag: string) => projectTags.has(normalize(tag));
  return tab.match === "all" ? tab.tags.every(test) : tab.tags.some(test);
}

function matchesFixedTab(project: Project, id: FixedTabId): boolean {
  switch (id) {
    case "all":
    case "archived":
      return true;
    case "favorites":
      return project.favorite;
    case "recent":
      return isRecent(project.lastOpenedAt);
    case "git":
      return project.kind !== "folder";
    case "folders":
      return project.kind === "folder";
    case "dirty":
      return (project.git?.dirtyCount ?? 0) > 0;
    case "missing":
      return !project.exists;
  }
}

export function matchesTab(project: Project, tabId: string, config: TabsConfig): boolean {
  if (tabId === "archived") return project.archived;
  if (project.archived) return false;
  if (isFixedTabId(tabId)) return matchesFixedTab(project, tabId);
  const custom = config.custom.find((tab) => tab.id === tabId);
  return custom ? matchesCustomTags(project, custom) : false;
}

export function countTab(projects: Project[], tabId: string, config: TabsConfig): number {
  return projects.filter((project) => matchesTab(project, tabId, config)).length;
}

export function allProjectTags(projects: Project[]): string[] {
  const byKey = new Map<string, string>();
  for (const project of projects) {
    for (const tag of project.tags) {
      const trimmed = tag.trim();
      const key = normalize(trimmed);
      if (key && !byKey.has(key)) byKey.set(key, trimmed);
    }
  }
  return [...byKey.values()].sort((a, b) => a.localeCompare(b, currentLocale()));
}

export function newCustomTabId(): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return `custom:${crypto.randomUUID()}`;
  }
  return `custom:${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}
