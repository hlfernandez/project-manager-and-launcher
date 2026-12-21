<script lang="ts">
  import type { ActionInput, ActionView } from "../types";
  import { t } from "../i18n/index.svelte";
  import { toActionDraft, type ActionDraft, type ActionEditor } from "../settings";

  interface Props {
    actionDrafts: ActionDraft[];
    defaultActionChoice: string;
    onSaveAction: (input: ActionInput) => Promise<ActionView[]>;
    onDeleteAction: (slug: string) => Promise<ActionView[]>;
    onResetAction: (slug: string) => Promise<ActionView[]>;
  }

  let {
    actionDrafts = $bindable(),
    defaultActionChoice = $bindable(),
    onSaveAction,
    onDeleteAction,
    onResetAction,
  }: Props = $props();

  let actionEditor = $state<ActionEditor | null>(null);
  let actionEditorError = $state<string | null>(null);
  let actionSaving = $state(false);
  let actionError = $state<string | null>(null);

  function startNewAction(): void {
    actionEditor = {
      isNew: true,
      slug: "",
      label: "",
      kind: "direct",
      argvText: "",
      requiresText: "",
      sessionMode: "none",
    };
    actionEditorError = null;
  }

  function editAction(draft: ActionDraft): void {
    actionEditor = {
      isNew: false,
      slug: draft.slug,
      label: draft.label,
      kind: draft.kind,
      argvText: draft.argvText,
      requiresText: draft.requiresText,
      sessionMode: draft.sessionMode,
    };
    actionEditorError = null;
  }

  function applyPreset(preset: "web-remote" | "web-local" | "app" | "terminal"): void {
    if (!actionEditor) return;
    if (preset === "web-remote") {
      actionEditor.label = t("settings.actionPresetWebRemote");
      actionEditor.kind = "direct";
      actionEditor.argvText = "xdg-open\n{url:remote}";
      actionEditor.requiresText = "xdg-open";
      actionEditor.sessionMode = "none";
    } else if (preset === "web-local") {
      actionEditor.label = t("settings.actionPresetWebLocal");
      actionEditor.kind = "direct";
      actionEditor.argvText = "xdg-open\n{url:local}";
      actionEditor.requiresText = "xdg-open";
      actionEditor.sessionMode = "none";
    } else if (preset === "app") {
      actionEditor.label = t("settings.actionPresetApp");
      actionEditor.kind = "direct";
      actionEditor.argvText = "app\n{path}";
      actionEditor.requiresText = "app";
      actionEditor.sessionMode = "none";
    } else {
      actionEditor.label = t("settings.actionPresetTerminal");
      actionEditor.kind = "terminal";
      actionEditor.argvText = "";
      actionEditor.requiresText = "";
      actionEditor.sessionMode = "none";
    }
    actionEditorError = null;
  }

  function parseArgv(value: string): string[] {
    return value
      .split("\n")
      .map((line) => line.trimEnd())
      .filter((line) => line.trim() !== "");
  }

  function parseRequires(value: string): string[] {
    return value
      .split(",")
      .map((item) => item.trim())
      .filter(Boolean);
  }

  function syncSavedAction(saved: ActionView): void {
    const existing = actionDrafts.find((draft) => draft.slug === saved.slug);
    if (existing) {
      actionDrafts = actionDrafts.map((draft) =>
        draft.slug === saved.slug
          ? {
              ...toActionDraft(saved),
              enabled: draft.enabled,
              shortcut: draft.shortcut,
            }
          : draft,
      );
    } else {
      actionDrafts = [...actionDrafts, toActionDraft(saved)];
    }
  }

  async function saveActionDefinition(): Promise<void> {
    if (!actionEditor || actionSaving) return;

    const label = actionEditor.label.trim();
    if (!label) {
      actionEditorError = t("settings.actionError");
      return;
    }

    const isNew = actionEditor.isNew;
    const requestedSlug = actionEditor.slug.trim().toLocaleLowerCase();
    if (isNew && requestedSlug) {
      if (!/^[a-z0-9][a-z0-9_-]*$/.test(requestedSlug)) {
        actionEditorError = t("settings.actionSlugError");
        return;
      }
      if (actionDrafts.some((draft) => draft.slug === requestedSlug)) {
        actionEditorError = t("settings.actionSlugError");
        return;
      }
    }

    const argv = parseArgv(actionEditor.argvText);
    if (actionEditor.kind === "direct" && argv.length === 0) {
      actionEditorError = t("settings.actionError");
      return;
    }

    const wasSlug = actionEditor.slug;
    const previousSlugs = new Set(actionDrafts.map((draft) => draft.slug));
    const input: ActionInput = {
      slug: isNew ? requestedSlug || null : actionEditor.slug,
      label,
      kind: actionEditor.kind,
      argv,
      requires: parseRequires(actionEditor.requiresText),
      sessionMode: actionEditor.sessionMode,
    };

    actionSaving = true;
    actionEditorError = null;
    try {
      const next = await onSaveAction(input);
      const saved = wasSlug
        ? next.find((action) => action.slug === wasSlug)
        : next.find((action) => !previousSlugs.has(action.slug));
      if (saved) syncSavedAction(saved);
      actionEditor = null;
    } catch {
      actionEditorError = t("settings.actionError");
    } finally {
      actionSaving = false;
    }
  }

  async function deleteActionDefinition(draft: ActionDraft): Promise<void> {
    if (!confirm(t("settings.confirmDeleteAction", { label: draft.label }))) return;
    try {
      await onDeleteAction(draft.slug);
      actionDrafts = actionDrafts.filter((item) => item.slug !== draft.slug);
      if (defaultActionChoice === draft.slug) defaultActionChoice = "";
      if (actionEditor?.slug === draft.slug) actionEditor = null;
    } catch {
      actionError = t("settings.actionError");
    }
  }

  async function resetActionDefinition(draft: ActionDraft): Promise<void> {
    try {
      const next = await onResetAction(draft.slug);
      const saved = next.find((action) => action.slug === draft.slug);
      if (saved) {
        syncSavedAction(saved);
        if (actionEditor?.slug === saved.slug) editAction(toActionDraft(saved));
      }
    } catch {
      actionError = t("settings.actionError");
    }
  }
</script>

<div class="settings-page">
  <div class="settings-page-head settings-page-head-row">
    <div>
      <h3>{t("settings.actions")}</h3>
      <p>{t("settings.actionsHint")}</p>
    </div>
    <button class="btn primary" onclick={startNewAction}>{t("settings.newAction")}</button>
  </div>

  <div class="settings-actions-layout">
    <div class="settings-card">
      <label class="form-row settings-default-action">
        <span>{t("settings.defaultAction")}</span>
        <select bind:value={defaultActionChoice}>
          <option value="">{t("settings.defaultActionAuto")}</option>
          {#each actionDrafts.filter((draft) => draft.enabled) as draft (draft.slug)}
            <option value={draft.slug}>{draft.label}</option>
          {/each}
        </select>
      </label>

      <div class="action-settings-list">
        {#each actionDrafts as draft (draft.slug)}
          <div class="action-settings-row">
            <input
              type="checkbox"
              bind:checked={draft.enabled}
              aria-label={`${t("settings.showAction")} ${draft.label}`}
            />
            <div class="action-settings-main">
              <span class="action-settings-name">{draft.label}</span>
              <span class="action-settings-meta">
                {draft.kind === "terminal" ? t("settings.actionTerminal") : t("settings.actionDirect")}
                · {draft.builtin ? t("settings.builtin") : t("settings.custom")}
                {#if draft.requiredUrlKeys.length > 0}
                  · {t("settings.requiredUrls", { keys: draft.requiredUrlKeys.join(", ") })}
                {/if}
              </span>
            </div>
            <select
              class="shortcut-select"
              bind:value={draft.shortcut}
              disabled={!draft.enabled}
              aria-label={`${t("settings.shortcut")} ${draft.label}`}
            >
              <option value="">{t("settings.noShortcut")}</option>
              {#each ["1", "2", "3", "4", "5", "6", "7", "8", "9"] as key (key)}
                <option value={key}>{key}</option>
              {/each}
            </select>
            <button class="mini-button" onclick={() => editAction(draft)}>{t("common.edit")}</button>
            {#if draft.builtin}
              <button class="mini-button" onclick={() => void resetActionDefinition(draft)}>
                {t("settings.restoreAction")}
              </button>
            {:else}
              <button class="mini-button" onclick={() => void deleteActionDefinition(draft)}>
                {t("common.delete")}
              </button>
            {/if}
          </div>
        {/each}
      </div>

      {#if actionError}
        <p class="form-error settings-inline-error" role="alert">{actionError}</p>
      {/if}
    </div>

    {#if actionEditor}
      <div class="custom-form action-editor settings-editor-card">
        <h4>{actionEditor.isNew ? t("settings.newAction") : t("settings.editAction")}</h4>
        <label class="form-row">
          <span>{t("settings.actionLabel")}</span>
          <input bind:value={actionEditor.label} />
        </label>
        {#if actionEditor.isNew}
          <label class="form-row">
            <span>{t("settings.actionSlug")}</span>
            <input bind:value={actionEditor.slug} placeholder="exemplo" />
          </label>
          <p class="modal-hint">{t("settings.actionSlugHint")}</p>
        {/if}
        <label class="form-row">
          <span>{t("settings.actionKind")}</span>
          <select bind:value={actionEditor.kind}>
            <option value="direct">{t("settings.actionDirect")}</option>
            <option value="terminal">{t("settings.actionTerminal")}</option>
          </select>
        </label>
        <label class="form-row">
          <span>{t("settings.actionArgv")}</span>
          <textarea bind:value={actionEditor.argvText} rows="4"></textarea>
        </label>
        <p class="modal-hint">{t("settings.actionArgvHint")}</p>
        <label class="form-row">
          <span>{t("settings.actionRequires")}</span>
          <input bind:value={actionEditor.requiresText} placeholder="code, git" />
        </label>
        <p class="modal-hint">{t("settings.actionRequiresHint")}</p>
        <label class="form-row">
          <span>{t("settings.actionSession")}</span>
          <select bind:value={actionEditor.sessionMode}>
            <option value="none">{t("settings.actionSessionNone")}</option>
            <option value="latest_session">{t("settings.actionSessionLatest")}</option>
          </select>
        </label>
        <div class="form-row">
          <span>{t("settings.actionTemplates")}</span>
          <div class="form-actions">
            <button class="btn" onclick={() => applyPreset("web-remote")}>
              {t("settings.actionPresetWebRemote")}
            </button>
            <button class="btn" onclick={() => applyPreset("web-local")}>
              {t("settings.actionPresetWebLocal")}
            </button>
            <button class="btn" onclick={() => applyPreset("app")}>
              {t("settings.actionPresetApp")}
            </button>
            <button class="btn" onclick={() => applyPreset("terminal")}>
              {t("settings.actionPresetTerminal")}
            </button>
          </div>
        </div>
        <p class="modal-hint">
          {t("settings.actionPlaceholders")}:
          <code>{t("settings.actionPlaceholdersHint")}</code>
        </p>
        {#if actionEditorError}
          <p class="form-error" role="alert">{actionEditorError}</p>
        {/if}
        <div class="form-actions">
          <button class="btn primary" onclick={() => void saveActionDefinition()} disabled={actionSaving}>
            {t("settings.actionSave")}
          </button>
          <button class="btn" onclick={() => (actionEditor = null)}>
            {t("settings.actionCancel")}
          </button>
        </div>
      </div>
    {:else}
      <div class="settings-editor-empty">
        <p class="muted small">{t("settings.editorPlaceholder")}</p>
      </div>
    {/if}
  </div>
</div>
