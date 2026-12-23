<script lang="ts">
  import { onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { listen } from "@tauri-apps/api/event";
  import { open } from "@tauri-apps/plugin-dialog";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import ProjectList from "./lib/components/ProjectList.svelte";
  import DetailPanel from "./lib/components/DetailPanel.svelte";
  import EmptyState from "./lib/components/EmptyState.svelte";
  import SettingsView from "./lib/components/SettingsView.svelte";
  import ProjectActionsDialog from "./lib/components/ProjectActionsDialog.svelte";
  import ProjectUrlsDialog from "./lib/components/ProjectUrlsDialog.svelte";
  import ProjectContextMenu from "./lib/components/ProjectContextMenu.svelte";
  import { api } from "./lib/api";
  import type {
    ActionInput,
    ActionSettingsInput,
    ActionView,
    Project,
    ProjectUrl,
    ScanRootInput,
    ScanRootView,
  } from "./lib/types";
  import { resolveDefaultAction } from "./lib/actions";
  import { errorMessage, normalize } from "./lib/utils";
  import {
    applyLocale,
    currentLocalePreference,
    parseLocalePreference,
    t,
    tp,
    type LocalePreference,
  } from "./lib/i18n/index.svelte";
  import {
    applyTheme,
    currentThemePreference,
    parseThemePreference,
    type ThemePreference,
  } from "./lib/theme.svelte";
  import {
    DEFAULT_TABS,
    matchesTab,
    normalizeTabsConfig,
    parseTabsConfig,
    serializeTabsConfig,
    visibleTabs,
    type TabsConfig,
  } from "./lib/tabs";

  type ProjectPatch = {
    name: string;
    notes: string;
    favorite: boolean;
    defaultActionSlug: string;
    tags: string[];
  };

  let projects = $state<Project[]>([]);
  let actions = $state<ActionView[]>([]);
  let scanRoots = $state<ScanRootView[]>([]);
  let selectedId = $state<number | null>(null);
  let query = $state("");
  let filter = $state("all");
  let tabsConfig = $state<TabsConfig>(DEFAULT_TABS);
  let defaultActionSlug = $state<string | null>(null);
  let appVersion = $state("");
  let settingsOpen = $state(false);
  let projectActionsOpen = $state(false);
  let projectUrlsOpen = $state(false);
  let contextMenu = $state<{ projectId: number; x: number; y: number } | null>(null);
  let loading = $state(true);
  let busy = $state(false);
  let refreshing = $state(false);
  let error = $state<string | null>(null);
  let toast = $state<string | null>(null);
  let searchEl: HTMLInputElement | undefined = $state();

  async function openSettings(): Promise<void> {
    contextMenu = null;
    await loadScanRoots();
    settingsOpen = true;
  }

  const filtered = $derived.by(() => {
    let list = projects.filter((project) => matchesTab(project, filter, tabsConfig));

    const needle = normalize(query.trim());
    if (needle) {
      list = list.filter((project) =>
        normalize(
          [
            project.name,
            project.displayPath,
            project.path,
            project.remoteUrl ?? "",
            project.notes,
            project.tags.join(" "),
          ].join(" "),
        ).includes(needle),
      );
    }

    return list;
  });

  const selected = $derived(projects.find((project) => project.id === selectedId) ?? null);
  const contextProject = $derived.by(() => {
    if (!contextMenu) return null;
    const id = contextMenu.projectId;
    return projects.find((project) => project.id === id) ?? null;
  });
  const availableTabs = $derived(visibleTabs(tabsConfig));

  async function loadPreferences(): Promise<void> {
    try {
      const settings = await api.getSettings();
      applyLocale(parseLocalePreference(settings["ui.locale"]));
      applyTheme(parseThemePreference(settings["ui.theme"]));
      defaultActionSlug = settings["default_action"] || null;
      tabsConfig = parseTabsConfig(settings);
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function loadScanRoots(): Promise<void> {
    try {
      scanRoots = await api.listScanRoots();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function saveSettings(payload: {
    locale: LocalePreference;
    theme: ThemePreference;
    tabs: TabsConfig;
    actions: ActionSettingsInput[];
    defaultAction: string;
    scanRoots: ScanRootInput[];
  }): Promise<boolean> {
    const clean = normalizeTabsConfig(payload.tabs);
    try {
      const values = {
        ...serializeTabsConfig(clean),
        "ui.locale": payload.locale,
        "ui.theme": payload.theme,
        default_action: payload.defaultAction,
      };
      await api.updateActionSettings(payload.actions);
      const savedRoots = await api.setScanRoots(payload.scanRoots);
      await Promise.all(
        Object.entries(values).map(([key, value]) => api.updateSetting(key, value)),
      );
      tabsConfig = clean;
      scanRoots = savedRoots;
      applyLocale(payload.locale);
      applyTheme(payload.theme);
      defaultActionSlug = payload.defaultAction || null;
      await load();
      settingsOpen = false;
      toast = t("toast.settingsSaved");
      return true;
    } catch (err) {
      error = errorMessage(err);
      return false;
    }
  }

  async function saveActionDefinition(input: ActionInput): Promise<ActionView[]> {
    try {
      const next = await api.upsertAction(input);
      actions = next;
      await load();
      return next;
    } catch (err) {
      error = errorMessage(err);
      throw err;
    }
  }

  async function deleteActionDefinition(slug: string): Promise<ActionView[]> {
    try {
      const next = await api.deleteAction(slug);
      actions = next;
      await load();
      return next;
    } catch (err) {
      error = errorMessage(err);
      throw err;
    }
  }

  async function resetActionDefinition(slug: string): Promise<ActionView[]> {
    try {
      const next = await api.resetAction(slug);
      actions = next;
      await load();
      return next;
    } catch (err) {
      error = errorMessage(err);
      throw err;
    }
  }

  async function load(): Promise<void> {
    try {
      const [nextProjects, nextActions] = await Promise.all([
        api.listProjects(),
        api.listActions(),
      ]);
      projects = nextProjects;
      actions = nextActions;
      if (selectedId === null || !nextProjects.some((project) => project.id === selectedId)) {
        selectedId = nextProjects[0]?.id ?? null;
      }
      error = null;
    } catch (err) {
      error = errorMessage(err);
    } finally {
      loading = false;
    }
  }

  async function refreshProjects(silent = false): Promise<void> {
    if (refreshing || busy) return;
    refreshing = true;
    try {
      const nextProjects = await api.refreshProjects();
      projects = nextProjects;
      if (selectedId === null || !nextProjects.some((project) => project.id === selectedId)) {
        selectedId = nextProjects[0]?.id ?? null;
      }
      error = null;
      if (!silent) {
        toast = t("toast.statusUpdated");
      }
    } catch (err) {
      error = errorMessage(err);
    } finally {
      refreshing = false;
    }
  }

  async function addProject(): Promise<void> {
    try {
      const picked = await open({
        directory: true,
        multiple: false,
        title: t("dialog.addProject"),
      });
      if (typeof picked !== "string") return;
      busy = true;
      const project = await api.addProject(picked);
      selectedId = project.id;
      await load();
      toast = t("toast.projectAdded", { name: project.name });
    } catch (err) {
      error = errorMessage(err);
    } finally {
      busy = false;
    }
  }

  async function scan(): Promise<void> {
    if (!scanRoots.some((root) => root.enabled)) {
      error = t("error.noScanRoots");
      return;
    }
    busy = true;
    try {
      const summary = await api.scanRoots(null, null);
      await load();
      await loadScanRoots();
      toast = t("toast.scanFinished", {
        found: summary.found,
        updated: summary.updated,
      });
      if (summary.errors.length > 0) {
        error = tp("toast.scanErrors", summary.errors.length);
      }
    } catch (err) {
      error = errorMessage(err);
    } finally {
      busy = false;
    }
  }

  async function launch(slug: string, project: Project | null = selected): Promise<void> {
    if (!project) return;
    try {
      const result = await api.launchProject(project.id, slug);
      const label =
        project.actions.find((action) => action.slug === slug)?.label ??
        actions.find((action) => action.slug === slug)?.label ??
        slug;
      if (slug === "opencode") {
        toast = result.opencodeSession
          ? t("toast.opencodeContinue", { name: project.name })
          : t("toast.opencodeNew", { name: project.name });
      } else {
        toast = `${label}: ${project.name}`;
      }
      await load();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function launchDefault(project: Project): void {
    const slug = resolveDefaultAction(project, defaultActionSlug);
    if (!slug) {
      error = t("error.noAvailableAction");
      return;
    }
    void launch(slug, project);
  }

  async function saveProject(patch: ProjectPatch): Promise<void> {
    if (!selected) return;
    const id = selected.id;
    try {
      await api.updateProject({
        id,
        name: patch.name.trim() || selected.name,
        notes: patch.notes,
        favorite: patch.favorite,
        defaultActionSlug: patch.defaultActionSlug,
      });
      await api.setProjectTags(id, patch.tags);
      await load();
      toast = t("toast.projectUpdated");
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function saveProjectActions(hidden: string[]): Promise<boolean> {
    if (!selected) return false;
    const id = selected.id;
    try {
      const updated = await api.setProjectHiddenActions(id, hidden);
      projects = projects.map((project) => (project.id === id ? updated : project));
      projectActionsOpen = false;
      toast = t("toast.actionsUpdated");
      return true;
    } catch (err) {
      error = errorMessage(err);
      return false;
    }
  }

  async function saveProjectUrls(urls: ProjectUrl[]): Promise<boolean> {
    if (!selected) return false;
    const id = selected.id;
    try {
      const updated = await api.setProjectUrls(id, urls);
      projects = projects.map((project) => (project.id === id ? updated : project));
      projectUrlsOpen = false;
      toast = t("toast.urlsUpdated");
      return true;
    } catch (err) {
      error = errorMessage(err);
      return false;
    }
  }

  async function toggleProjectActionPack(packId: string, enabled: boolean): Promise<boolean> {
    if (!selected) return false;
    const id = selected.id;
    try {
      const updated = await api.setProjectActionPackEnabled(packId, enabled);
      projects = projects.map((project) => (project.id === id ? updated : project));
      return true;
    } catch (err) {
      error = errorMessage(err);
      return false;
    }
  }

  async function reloadActionPacks(): Promise<boolean> {
    try {
      const errors = await api.reloadProjectActionPacks();
      await load();
      if (errors.length > 0) {
        error = errors.join("\n");
        return false;
      }
      toast = t("toast.actionPacksReloaded");
      return true;
    } catch (err) {
      error = errorMessage(err);
      return false;
    }
  }

  async function archiveCurrent(): Promise<void> {
    if (!selected) return;
    const next = !selected.archived;
    const message = next
      ? t("confirm.archive", { name: selected.name })
      : t("confirm.unarchive", { name: selected.name });
    if (!confirm(message)) return;
    try {
      await api.archiveProject(selected.id, next);
      await load();
      const verb = next ? t("detail.archive") : t("detail.unarchive");
      toast = `${verb}: ${selected.name}`;
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function deleteCurrent(): Promise<void> {
    if (!selected) return;
    if (!confirm(t("confirm.deleteProject", { name: selected.name }))) {
      return;
    }
    const name = selected.name;
    try {
      await api.deleteProject(selected.id);
      selectedId = null;
      await load();
      toast = t("toast.metadataDeleted", { name });
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function refreshCurrent(): Promise<void> {
    if (!selected) return;
    try {
      await api.refreshProject(selected.id);
      await load();
      toast = t("toast.statusUpdated");
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function moveSelection(delta: number): void {
    if (filtered.length === 0) return;
    const current = filtered.findIndex((project) => project.id === selectedId);
    const index = current < 0 ? 0 : current;
    const next = Math.max(0, Math.min(filtered.length - 1, index + delta));
    selectedId = filtered[next].id;
  }

  function handleContextMenu(event: MouseEvent): void {
    event.preventDefault();
    const target = event.target instanceof Element ? event.target : null;
    const row = target?.closest<HTMLElement>("[data-project-id]");
    const id = row ? Number(row.dataset.projectId) : Number.NaN;

    if (!Number.isFinite(id) || !projects.some((project) => project.id === id)) {
      contextMenu = null;
      return;
    }

    selectedId = id;
    contextMenu = { projectId: id, x: event.clientX, y: event.clientY };
  }

  async function copyProjectPath(project: Project): Promise<void> {
    try {
      await navigator.clipboard.writeText(project.path);
      toast = t("contextMenu.pathCopied");
    } catch {
      error = t("contextMenu.copyFailed");
    }
  }

  function handleKey(event: KeyboardEvent): void {
    if (contextMenu) return;

    const target = event.target as HTMLElement | null;
    const inField =
      target !== null &&
      (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.tagName === "SELECT");

    if (projectUrlsOpen) {
      if (event.key === "Escape") {
        event.preventDefault();
        projectUrlsOpen = false;
      }
      return;
    }
    if (projectActionsOpen) {
      if (event.key === "Escape") {
        event.preventDefault();
        projectActionsOpen = false;
      }
      return;
    }
    if (settingsOpen) {
      if (event.key === "Escape") {
        event.preventDefault();
        settingsOpen = false;
      }
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key === ",") {
      event.preventDefault();
      void openSettings();
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === "f") {
      event.preventDefault();
      searchEl?.focus();
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === "n") {
      event.preventDefault();
      void addProject();
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === "r") {
      event.preventDefault();
      void refreshProjects();
      return;
    }
    if (event.key === "Escape") {
      query = "";
      return;
    }
    if (inField) return;

    if (event.key === "ArrowDown" || event.key === "j") {
      event.preventDefault();
      moveSelection(1);
      return;
    }
    if (event.key === "ArrowUp" || event.key === "k") {
      event.preventDefault();
      moveSelection(-1);
      return;
    }
    if (event.key === "Enter" && selected) {
      event.preventDefault();
      launchDefault(selected);
      return;
    }
    if (/^[1-9]$/.test(event.key) && !event.ctrlKey && !event.metaKey && !event.altKey) {
      const action = selected?.actions.find(
        (item) => item.shortcut === event.key && item.visible && item.available,
      );
      if (action && selected) {
        event.preventDefault();
        void launch(action.slug, selected);
      }
      return;
    }
  }

  onMount(() => {
    void loadPreferences();
    void loadScanRoots();
    void getVersion()
      .then((version) => {
        appVersion = version;
      })
      .catch(() => {
        // A versión é informativa; non debe impedir o arranque.
      });
    void load().then(() => void refreshProjects(true));
    let unlisten: (() => void) | null = null;
    void listen<number>("project://added", () => {
      void load();
    }).then((stop) => {
      unlisten = stop;
    });
    return () => {
      unlisten?.();
    };
  });

  $effect(() => {
    if (!availableTabs.some((tab) => tab.id === filter)) {
      filter = availableTabs[0]?.id ?? "all";
    }
  });

  $effect(() => {
    if (!toast) return;
    const timeout = setTimeout(() => {
      toast = null;
    }, 3500);
    return () => clearTimeout(timeout);
  });
</script>

<svelte:window onkeydown={handleKey} oncontextmenu={handleContextMenu} />

<div class="app-shell">
  {#if settingsOpen}
    <SettingsView
      config={tabsConfig}
      locale={currentLocalePreference()}
      theme={currentThemePreference()}
      version={appVersion}
      {actions}
      defaultAction={defaultActionSlug ?? ""}
      {projects}
      {scanRoots}
      onSaveAction={saveActionDefinition}
      onDeleteAction={deleteActionDefinition}
      onResetAction={resetActionDefinition}
      onSave={saveSettings}
      onClose={() => (settingsOpen = false)}
    />
  {:else}
  <header class="toolbar">
    <div class="search-box">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="11" cy="11" r="7" />
        <path d="m20 20-3.5-3.5" />
      </svg>
      <input
        bind:this={searchEl}
        bind:value={query}
        type="search"
        placeholder={t("search.placeholder")}
        aria-label={t("search.label")}
      />
      <kbd>Ctrl F</kbd>
    </div>

    <div class="toolbar-actions">
      <button
        class="btn"
        onclick={() => void refreshProjects()}
        disabled={busy || refreshing}
        title={t("toolbar.refreshTitle")}
      >
        {refreshing ? t("toolbar.refreshing") : t("toolbar.refresh")}
      </button>
      <button
        class="btn"
        onclick={() => void scan()}
        disabled={busy || refreshing}
        title={t("toolbar.scanTitle")}
      >
        {busy ? t("toolbar.scanning") : t("toolbar.scan")}
      </button>
      <button
        class="btn primary"
        onclick={() => void addProject()}
        disabled={busy || refreshing}
        title={t("toolbar.addTitle")}
      >
        {t("toolbar.add")}
      </button>
      <button
        class="icon-button toolbar-settings"
        onclick={() => void openSettings()}
        title={t("toolbar.settingsTitle")}
        aria-label={t("toolbar.settingsLabel")}
      >
        ⚙
      </button>
    </div>
  </header>

  <div class="workspace">
    <Sidebar
      {projects}
      {filter}
      tabs={tabsConfig}
      onFilter={(next) => (filter = next)}
    />

    <main class="list-pane" aria-label={t("list.aria")}>
      {#if loading}
        <div class="skeleton-list" aria-label={t("list.loading")}>
          {#each Array(6) as _}
            <div class="skeleton-row"></div>
          {/each}
        </div>
      {:else if filtered.length === 0}
        <EmptyState
          hasProjects={projects.length > 0}
          {busy}
          onAdd={() => void addProject()}
          onScan={() => void scan()}
        />
      {:else}
        <ProjectList
          projects={filtered}
          {selectedId}
          onSelect={(id) => (selectedId = id)}
          onLaunchDefault={(project) => launchDefault(project)}
        />
      {/if}
    </main>

    {#if selected}
      {#key selected.id}
        <DetailPanel
          project={selected}
          onLaunch={(slug) => void launch(slug)}
          onSave={(patch) => saveProject(patch)}
          onArchive={() => void archiveCurrent()}
          onDelete={() => void deleteCurrent()}
          onRefresh={() => void refreshCurrent()}
          onConfigureActions={() => (projectActionsOpen = true)}
          onConfigureUrls={() => (projectUrlsOpen = true)}
        />
      {/key}
    {/if}
  </div>

  <footer class="statusbar">
    <span>{tp("status.projects", projects.filter((project) => !project.archived).length)}</span>
    <span>
      {t("status.git", {
        count: projects.filter((project) => project.kind !== "folder" && !project.archived).length,
      })}
    </span>
    <span>{tp("status.folders", projects.filter((project) => project.kind === "folder" && !project.archived).length)}</span>
    {#if actions.length > 0}
      <span class="status-spacer"></span>
      <span>
        {t("status.actions", {
          available: actions.filter((action) => action.available).length,
          total: actions.length,
        })}
      </span>
    {/if}
    {#if appVersion}
      {#if actions.length === 0}
        <span class="status-spacer"></span>
      {/if}
      <span class="status-version">v{appVersion}</span>
    {/if}
  </footer>
  {/if}

  {#if toast}
    <div class="toast" role="status">{toast}</div>
  {/if}

  {#if !settingsOpen && projectActionsOpen && selected}
    <ProjectActionsDialog
      project={selected}
      onSave={saveProjectActions}
      onTogglePack={toggleProjectActionPack}
      onReloadPacks={reloadActionPacks}
      onClose={() => (projectActionsOpen = false)}
    />
  {/if}

  {#if !settingsOpen && projectUrlsOpen && selected}
    <ProjectUrlsDialog
      project={selected}
      onSave={saveProjectUrls}
      onClose={() => (projectUrlsOpen = false)}
    />
  {/if}

  {#if !settingsOpen && contextMenu && contextProject}
    <ProjectContextMenu
      project={contextProject}
      x={contextMenu.x}
      y={contextMenu.y}
      defaultActionSlug={defaultActionSlug}
      onOpenDefault={() => launchDefault(contextProject)}
      onCopyPath={() => void copyProjectPath(contextProject)}
      onConfigureActions={() => (projectActionsOpen = true)}
      onConfigureUrls={() => (projectUrlsOpen = true)}
      onArchive={() => void archiveCurrent()}
      onDelete={() => void deleteCurrent()}
      onClose={() => (contextMenu = null)}
    />
  {/if}

  {#if error}
    <div class="error-banner" role="alert">
      <span>{error}</span>
      <button class="icon-button" onclick={() => (error = null)} aria-label={t("error.close")}>×</button>
    </div>
  {/if}
</div>
