<script lang="ts">
  import { untrack } from "svelte";
  import type { ActionInput, ActionSettingsInput, ActionView, Project } from "../types";
  import { t, type LocalePreference } from "../i18n/index.svelte";
  import { type ThemePreference } from "../theme.svelte";
  import {
    FIXED_TABS,
    allProjectTags,
    newCustomTabId,
    type CustomTab,
    type FixedTabId,
    type TabsConfig,
    type TagMatch,
  } from "../tabs";
  import { normalize, parseTags } from "../utils";

  interface Props {
    config: TabsConfig;
    locale: LocalePreference;
    theme: ThemePreference;
    version: string;
    actions: ActionView[];
    defaultAction: string;
    projects: Project[];
    onSaveAction: (input: ActionInput) => Promise<ActionView[]>;
    onDeleteAction: (slug: string) => Promise<ActionView[]>;
    onResetAction: (slug: string) => Promise<ActionView[]>;
    onSave: (payload: {
      locale: LocalePreference;
      theme: ThemePreference;
      tabs: TabsConfig;
      actions: ActionSettingsInput[];
      defaultAction: string;
    }) => Promise<boolean>;
    onClose: () => void;
  }

  let {
    config,
    locale,
    theme,
    version,
    actions,
    defaultAction,
    projects,
    onSaveAction,
    onDeleteAction,
    onResetAction,
    onSave,
    onClose,
  }: Props = $props();

  type ActionDraft = {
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

  type ActionEditor = {
    isNew: boolean;
    slug: string;
    label: string;
    kind: "direct" | "terminal";
    argvText: string;
    requiresText: string;
    sessionMode: "none" | "latest_session";
  };

  function toDraft(action: ActionView): ActionDraft {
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

  let hidden = $state<FixedTabId[]>(untrack(() => [...config.hidden]));
  let order = $state<FixedTabId[]>(untrack(() => [...config.order]));
  let custom = $state<CustomTab[]>(
    untrack(() => config.custom.map((tab) => ({ ...tab, tags: [...tab.tags] }))),
  );
  let localeChoice = $state<LocalePreference>(untrack(() => locale));
  let themeChoice = $state<ThemePreference>(untrack(() => theme));
  let defaultActionChoice = $state(untrack(() => defaultAction));
  let actionDrafts = $state<ActionDraft[]>(untrack(() => actions.map(toDraft)));
  let actionEditor = $state<ActionEditor | null>(null);
  let actionEditorError = $state<string | null>(null);
  let actionSaving = $state(false);

  let editingId = $state<string | null>(null);
  let formLabel = $state("");
  let formTags = $state("");
  let formMatch = $state<TagMatch>("any");
  let formError = $state<string | null>(null);
  let actionError = $state<string | null>(null);
  let saving = $state(false);

  const allTags = $derived(allProjectTags(projects));
  const selectedTags = $derived(parseTags(formTags));

  function isVisible(id: FixedTabId): boolean {
    return !hidden.includes(id);
  }

  function toggleFixed(id: FixedTabId, visible: boolean): void {
    if (id === "all") return;
    hidden = visible ? hidden.filter((item) => item !== id) : [...hidden, id];
  }

  function moveFixed(index: number, delta: number): void {
    const target = index + delta;
    if (index < 0 || index >= order.length || target < 0 || target >= order.length) return;
    if (order[index] === "all" || order[target] === "all") return;
    const next = [...order];
    [next[index], next[target]] = [next[target], next[index]];
    order = next;
  }

  function toggleTag(tag: string): void {
    const current = parseTags(formTags);
    const key = normalize(tag);
    const exists = current.some((item) => normalize(item) === key);
    const next = exists ? current.filter((item) => normalize(item) !== key) : [...current, tag];
    formTags = next.join(", ");
  }

  function isTagSelected(tag: string): boolean {
    const key = normalize(tag);
    return selectedTags.some((item) => normalize(item) === key);
  }

  function resetForm(): void {
    editingId = null;
    formLabel = "";
    formTags = "";
    formMatch = "any";
    formError = null;
  }

  function editCustom(tab: CustomTab): void {
    editingId = tab.id;
    formLabel = tab.label;
    formTags = tab.tags.join(", ");
    formMatch = tab.match;
    formError = null;
  }

  function submitCustom(): void {
    const label = formLabel.trim();
    const tags = parseTags(formTags);
    if (!label) {
      formError = t("settings.errorName");
      return;
    }
    if (tags.length === 0) {
      formError = t("settings.errorTags");
      return;
    }
    const key = normalize(label);
    if (custom.some((tab) => tab.id !== editingId && normalize(tab.label) === key)) {
      formError = t("settings.errorDuplicate");
      return;
    }

    if (editingId) {
      custom = custom.map((tab) =>
        tab.id === editingId ? { ...tab, label, tags, match: formMatch } : tab,
      );
    } else {
      custom = [...custom, { id: newCustomTabId(), label, tags, match: formMatch }];
    }
    resetForm();
  }

  function removeCustom(tab: CustomTab): void {
    if (!confirm(t("settings.confirmDelete", { label: tab.label }))) return;
    custom = custom.filter((item) => item.id !== tab.id);
    if (editingId === tab.id) resetForm();
  }

  function moveCustom(index: number, delta: number): void {
    const target = index + delta;
    if (index < 0 || index >= custom.length || target < 0 || target >= custom.length) return;
    const next = [...custom];
    [next[index], next[target]] = [next[target], next[index]];
    custom = next;
  }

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
              ...toDraft(saved),
              enabled: draft.enabled,
              shortcut: draft.shortcut,
            }
          : draft,
      );
    } else {
      actionDrafts = [...actionDrafts, toDraft(saved)];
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
        if (actionEditor?.slug === saved.slug) editAction(toDraft(saved));
      }
    } catch {
      actionError = t("settings.actionError");
    }
  }

  async function save(): Promise<void> {
    if (saving) return;
    if (editingId) {
      formError = t("settings.errorEditing");
      return;
    }
    actionError = null;
    const shortcuts = new Set<string>();
    for (const draft of actionDrafts) {
      if (!draft.enabled || !draft.shortcut) continue;
      if (shortcuts.has(draft.shortcut)) {
        actionError = t("settings.duplicateShortcut");
        return;
      }
      shortcuts.add(draft.shortcut);
    }

    const defaultIsEnabled = actionDrafts.some(
      (draft) => draft.slug === defaultActionChoice && draft.enabled,
    );
    const nextDefault = defaultIsEnabled ? defaultActionChoice : "";
    defaultActionChoice = nextDefault;

    saving = true;
    try {
      await onSave({
        locale: localeChoice,
        theme: themeChoice,
        tabs: { hidden, order, custom },
        actions: actionDrafts.map((draft) => ({
          slug: draft.slug,
          enabled: draft.enabled,
          shortcut: draft.enabled ? draft.shortcut || null : null,
        })),
        defaultAction: nextDefault,
      });
    } finally {
      saving = false;
    }
  }
</script>

<div
  class="modal-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onClose();
  }}
>
  <div class="modal" role="dialog" aria-modal="true" aria-labelledby="settings-title">
    <header class="modal-head">
      <h2 id="settings-title">{t("settings.title")}</h2>
      <button
        class="icon-button"
        onclick={onClose}
        aria-label={t("settings.close")}
        title={t("settings.close")}
      >×</button>
    </header>

    <div class="modal-body">
      <section class="modal-section">
        <h3>{t("settings.general")}</h3>
        <label class="form-row">
          <span>{t("settings.language")}</span>
          <select bind:value={localeChoice}>
            <option value="gl">{t("settings.language.gl")}</option>
            <option value="en">{t("settings.language.en")}</option>
            <option value="system">{t("settings.language.system")}</option>
          </select>
        </label>
        <label class="form-row">
          <span>{t("settings.theme")}</span>
          <select bind:value={themeChoice}>
            <option value="system">{t("settings.theme.system")}</option>
            <option value="light">{t("settings.theme.light")}</option>
            <option value="dark">{t("settings.theme.dark")}</option>
          </select>
        </label>
        <p class="modal-hint">{t("settings.generalHint")}</p>
        {#if version}
          <p class="version-line">Project Manager v{version}</p>
        {/if}
      </section>

      <section class="modal-section">
        <div class="section-head">
          <h3>{t("settings.actions")}</h3>
          <button class="mini-button" onclick={startNewAction}>{t("settings.newAction")}</button>
        </div>
        <p class="modal-hint">{t("settings.actionsHint")}</p>
        <label class="form-row">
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

        {#if actionEditor}
          <div class="custom-form action-editor">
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
        {/if}

        {#if actionError}
          <p class="form-error" role="alert">{actionError}</p>
        {/if}
      </section>

      <section class="modal-section">
        <h3>{t("settings.fixedTabs")}</h3>
        <p class="modal-hint">{t("settings.fixedHint")}</p>
        <div class="fixed-tab-list">
          {#each order as id, index (id)}
            {@const definition = FIXED_TABS.find((tab) => tab.id === id)}
            {#if definition}
              {@const label = t(definition.labelKey)}
              <div class="fixed-tab-row">
                <input
                  type="checkbox"
                  checked={id === "all" || isVisible(id)}
                  disabled={id === "all"}
                  onchange={(event) => toggleFixed(id, event.currentTarget.checked)}
                  aria-label={t("settings.showTab", { label })}
                />
                <span class="fixed-tab-name">{label}</span>
                {#if id === "all"}
                  <span class="match-badge">{t("settings.fixed")}</span>
                {:else}
                  <span class="order-buttons">
                    <button
                      class="order-button"
                      onclick={() => moveFixed(index, -1)}
                      disabled={index <= 1}
                      aria-label={t("settings.moveUpTab", { label })}
                      title={t("settings.moveUpTab", { label })}
                    >↑</button>
                    <button
                      class="order-button"
                      onclick={() => moveFixed(index, 1)}
                      disabled={index === 0 || index === order.length - 1}
                      aria-label={t("settings.moveDownTab", { label })}
                      title={t("settings.moveDownTab", { label })}
                    >↓</button>
                  </span>
                {/if}
              </div>
            {/if}
          {/each}
        </div>
      </section>

      <section class="modal-section">
        <h3>{t("settings.customTabs")}</h3>
        <p class="modal-hint">{t("settings.customHint")}</p>

        {#if custom.length > 0}
          <div class="custom-tab-list">
            {#each custom as tab, index (tab.id)}
              <div class="custom-tab-row">
                <div class="custom-tab-info">
                  <div class="custom-tab-name">{tab.label}</div>
                  <div class="custom-tab-meta">
                    {#each tab.tags as tag (tag)}
                      <span class="tag-chip">{tag}</span>
                    {/each}
                    <span class="match-badge">
                      {tab.match === "all" ? t("settings.matchAll") : t("settings.matchAny")}
                    </span>
                  </div>
                </div>
                <span class="order-buttons">
                  <button
                    class="order-button"
                    onclick={() => moveCustom(index, -1)}
                    disabled={index === 0}
                    aria-label={t("settings.moveUpTab", { label: tab.label })}
                    title={t("settings.moveUpTab", { label: tab.label })}
                  >↑</button>
                  <button
                    class="order-button"
                    onclick={() => moveCustom(index, 1)}
                    disabled={index === custom.length - 1}
                    aria-label={t("settings.moveDownTab", { label: tab.label })}
                    title={t("settings.moveDownTab", { label: tab.label })}
                  >↓</button>
                </span>
                <button class="mini-button" onclick={() => editCustom(tab)}>{t("common.edit")}</button>
                <button class="mini-button" onclick={() => removeCustom(tab)}>{t("common.delete")}</button>
              </div>
            {/each}
          </div>
        {:else}
          <p class="muted small">{t("settings.noCustom")}</p>
        {/if}

        <div class="custom-form">
          <h4>{editingId ? t("settings.editTab") : t("settings.newTab")}</h4>
          <label class="form-row">
            <span>{t("settings.name")}</span>
            <input bind:value={formLabel} placeholder={t("settings.namePlaceholder")} />
          </label>
          <label class="form-row">
            <span>{t("settings.tags")}</span>
            <input bind:value={formTags} placeholder={t("settings.tagsPlaceholder")} />
          </label>
          {#if allTags.length > 0}
            <div class="tag-suggestions" aria-label={t("settings.existingTags")}>
              {#each allTags as tag (tag)}
                <button
                  type="button"
                  class="tag-suggestion"
                  class:selected={isTagSelected(tag)}
                  onclick={() => toggleTag(tag)}
                  aria-pressed={isTagSelected(tag)}
                >
                  {tag}
                </button>
              {/each}
            </div>
          {/if}
          <label class="form-row">
            <span>{t("settings.match")}</span>
            <select bind:value={formMatch}>
              <option value="any">{t("settings.matchAnyOption")}</option>
              <option value="all">{t("settings.matchAllOption")}</option>
            </select>
          </label>
          {#if formError}
            <p class="form-error" role="alert">{formError}</p>
          {/if}
          <div class="form-actions">
            <button class="btn primary" onclick={submitCustom}>
              {editingId ? t("settings.saveTab") : t("settings.addTab")}
            </button>
            {#if editingId}
              <button class="btn" onclick={resetForm}>{t("settings.cancelEdit")}</button>
            {/if}
          </div>
        </div>
      </section>
    </div>

    <footer class="modal-foot">
      <span class="muted small">{t("settings.footerHint")}</span>
      <button class="btn" onclick={onClose} disabled={saving}>{t("settings.cancel")}</button>
      <button class="btn primary" onclick={() => void save()} disabled={saving}>
        {saving ? t("settings.saving") : t("settings.save")}
      </button>
    </footer>
  </div>
</div>
