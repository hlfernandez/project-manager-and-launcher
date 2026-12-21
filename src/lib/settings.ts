import type { ActionView } from "./types";

export type ActionDraft = {
  slug: string;
  label: string;
  kind: "direct" | "terminal";
  argvText: string;
  requiresText: string;
  sessionMode: "none" | "latest_session";
  builtin: boolean;
  sortOrder: number;
  enabled: boolean;
  shortcut: string;
  requiredUrlKeys: string[];
};

export type ActionEditor = {
  isNew: boolean;
  slug: string;
  label: string;
  kind: "direct" | "terminal";
  argvText: string;
  requiresText: string;
  sessionMode: "none" | "latest_session";
};

export function toActionDraft(action: ActionView): ActionDraft {
  return {
    slug: action.slug,
    label: action.label,
    kind: action.kind,
    argvText: action.argv.join("\n"),
    requiresText: action.requires.join(", "),
    sessionMode: action.sessionMode,
    builtin: action.builtin,
    sortOrder: action.sortOrder,
    enabled: action.enabled,
    shortcut: action.shortcut ?? "",
    requiredUrlKeys: action.requiredUrlKeys,
  };
}
