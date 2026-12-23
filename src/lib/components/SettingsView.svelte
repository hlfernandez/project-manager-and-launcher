<script lang="ts">
  import { untrack } from "svelte";
  import type {
    ActionInput,
    ActionSettingsInput,
    ActionView,
    Project,
    ScanRootInput,
    ScanRootView,
  } from "../types";
  import { t, type LocalePreference } from "../i18n/index.svelte";
  import type { ThemePreference } from "../theme.svelte";
  import type { CustomTab, FixedTabId, TabsConfig } from "../tabs";
  import {
    toActionDraft,
    toScanRootDraft,
    type ActionDraft,
    type ScanRootDraft,
  } from "../settings";
  import SettingsGeneralSection from "./SettingsGeneralSection.svelte";
  import SettingsActionsSection from "./SettingsActionsSection.svelte";
  import SettingsCatalogSection from "./SettingsCatalogSection.svelte";
  import SettingsScanRootsSection from "./SettingsScanRootsSection.svelte";

  interface Props {
    config: TabsConfig;
    locale: LocalePreference;
    theme: ThemePreference;
    version: string;
    actions: ActionView[];
    defaultAction: string;
    projects: Project[];
    scanRoots: ScanRootView[];
    onSaveAction: (input: ActionInput) => Promise<ActionView[]>;
    onDeleteAction: (slug: string) => Promise<ActionView[]>;
    onResetAction: (slug: string) => Promise<ActionView[]>;
    onSave: (payload: {
      locale: LocalePreference;
      theme: ThemePreference;
      tabs: TabsConfig;
      actions: ActionSettingsInput[];
      defaultAction: string;
      scanRoots: ScanRootInput[];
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
    scanRoots,
    onSaveAction,
    onDeleteAction,
    onResetAction,
    onSave,
    onClose,
  }: Props = $props();

  type SectionId = "general" | "actions" | "catalog" | "scan";

  const sections: { id: SectionId; labelKey: Parameters<typeof t>[0] }[] = [
    { id: "general", labelKey: "settings.general" },
    { id: "actions", labelKey: "settings.actions" },
    { id: "catalog", labelKey: "settings.catalog" },
    { id: "scan", labelKey: "settings.scan" },
  ];

  let section = $state<SectionId>("general");
  let hidden = $state<FixedTabId[]>(untrack(() => [...config.hidden]));
  let order = $state<FixedTabId[]>(untrack(() => [...config.order]));
  let custom = $state<CustomTab[]>(
    untrack(() => config.custom.map((tab) => ({ ...tab, tags: [...tab.tags] }))),
  );
  let localeChoice = $state<LocalePreference>(untrack(() => locale));
  let themeChoice = $state<ThemePreference>(untrack(() => theme));
  let defaultActionChoice = $state(untrack(() => defaultAction));
  let actionDrafts = $state<ActionDraft[]>(untrack(() => actions.map(toActionDraft)));
  let scanRootsDraft = $state<ScanRootDraft[]>(
    untrack(() => scanRoots.map(toScanRootDraft)),
  );
  let editingId = $state<string | null>(null);
  let validationError = $state<string | null>(null);
  let saving = $state(false);

  function selectSection(next: SectionId): void {
    section = next;
    validationError = null;
  }

  async function save(): Promise<void> {
    if (saving) return;
    if (editingId) {
      validationError = t("settings.errorEditing");
      section = "catalog";
      return;
    }
    validationError = null;

    const shortcuts = new Set<string>();
    for (const draft of actionDrafts) {
      if (!draft.enabled || !draft.shortcut) continue;
      if (shortcuts.has(draft.shortcut)) {
        validationError = t("settings.duplicateShortcut");
        section = "actions";
        return;
      }
      shortcuts.add(draft.shortcut);
    }

    const defaultIsEnabled = actionDrafts.some(
      (draft) => draft.slug === defaultActionChoice && draft.enabled,
    );
    const nextDefault = defaultIsEnabled ? defaultActionChoice : "";
    defaultActionChoice = nextDefault;

    const rootPaths = new Set<string>();
    for (const root of scanRootsDraft) {
      if (rootPaths.has(root.path)) {
        validationError = t("settings.scanRootDuplicate");
        section = "scan";
        return;
      }
      rootPaths.add(root.path);
    }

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
        scanRoots: scanRootsDraft.map((root) => ({
          path: root.path,
          maxDepth: Math.min(6, Math.max(1, root.maxDepth)),
          enabled: root.enabled,
        })),
      });
    } finally {
      saving = false;
    }
  }
</script>

<div class="settings-view" role="dialog" aria-modal="true" aria-labelledby="settings-title">
  <header class="settings-header">
    <button
      class="icon-button settings-back"
      onclick={onClose}
      aria-label={t("settings.back")}
      title={t("settings.back")}
    >←</button>
    <h2 id="settings-title">{t("settings.title")}</h2>
  </header>

  <div class="settings-layout">
    <nav class="settings-nav" aria-label={t("settings.navLabel")}>
      {#each sections as item (item.id)}
        <button
          class="settings-nav-item"
          class:active={section === item.id}
          onclick={() => selectSection(item.id)}
          aria-current={section === item.id ? "page" : undefined}
        >
          {t(item.labelKey)}
        </button>
      {/each}
      {#if version}
        <div class="settings-nav-foot">Project Manager v{version}</div>
      {/if}
    </nav>

    <div class="settings-content">
      {#if section === "general"}
        <SettingsGeneralSection bind:localeChoice bind:themeChoice {version} />
      {:else if section === "actions"}
        <SettingsActionsSection
          bind:actionDrafts
          bind:defaultActionChoice
          {onSaveAction}
          {onDeleteAction}
          {onResetAction}
        />
      {:else if section === "catalog"}
        <SettingsCatalogSection
          bind:hidden
          bind:order
          bind:custom
          bind:editingId
          {projects}
        />
      {:else}
        <SettingsScanRootsSection bind:scanRoots={scanRootsDraft} />
      {/if}
    </div>
  </div>

  <footer class="settings-footer">
    {#if validationError}
      <span class="form-error settings-footer-message" role="alert">{validationError}</span>
    {:else}
      <span class="muted small">{t("settings.footerHint")}</span>
    {/if}
    <button class="btn" onclick={onClose} disabled={saving}>{t("settings.cancel")}</button>
    <button class="btn primary" onclick={() => void save()} disabled={saving}>
      {saving ? t("settings.saving") : t("settings.save")}
    </button>
  </footer>
</div>
