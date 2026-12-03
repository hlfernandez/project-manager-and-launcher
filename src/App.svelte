<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { open } from "@tauri-apps/plugin-dialog";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import ProjectList from "./lib/components/ProjectList.svelte";
  import DetailPanel from "./lib/components/DetailPanel.svelte";
  import EmptyState from "./lib/components/EmptyState.svelte";
  import { api } from "./lib/api";
  import type { ActionView, Project } from "./lib/types";
  import { errorMessage, isRecent, normalize } from "./lib/utils";

  type ProjectPatch = {
    name: string;
    notes: string;
    favorite: boolean;
    defaultActionSlug: string;
    tags: string[];
  };

  let projects = $state<Project[]>([]);
  let actions = $state<ActionView[]>([]);
  let selectedId = $state<number | null>(null);
  let query = $state("");
  let filter = $state("all");
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let toast = $state<string | null>(null);
  let searchEl: HTMLInputElement | undefined = $state();

  const filtered = $derived.by(() => {
    let list = projects.slice();

    if (filter !== "archived") {
      list = list.filter((project) => !project.archived);
    }

    switch (filter) {
      case "favorites":
        list = list.filter((project) => project.favorite);
        break;
      case "recent":
        list = list.filter((project) => isRecent(project.lastOpenedAt));
        break;
      case "git":
        list = list.filter((project) => project.kind !== "folder");
        break;
      case "folders":
        list = list.filter((project) => project.kind === "folder");
        break;
      case "dirty":
        list = list.filter((project) => (project.git?.dirtyCount ?? 0) > 0);
        break;
      case "missing":
        list = list.filter((project) => !project.exists);
        break;
      case "archived":
        list = list.filter((project) => project.archived);
        break;
    }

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

  async function addProject(): Promise<void> {
    try {
      const picked = await open({
        directory: true,
        multiple: false,
        title: "Engadir proxecto",
      });
      if (typeof picked !== "string") return;
      busy = true;
      const project = await api.addProject(picked);
      selectedId = project.id;
      await load();
      toast = `Engadido: ${project.name}`;
    } catch (err) {
      error = errorMessage(err);
    } finally {
      busy = false;
    }
  }

  async function scan(): Promise<void> {
    busy = true;
    try {
      const summary = await api.scanRoots(null, 3);
      await load();
      toast = `Escaneo rematado: ${summary.found} novos, ${summary.updated} actualizados`;
      if (summary.errors.length > 0) {
        error = `${summary.errors.length} erro(s) durante o escaneo`;
      }
    } catch (err) {
      error = errorMessage(err);
    } finally {
      busy = false;
    }
  }

  async function launch(slug: string): Promise<void> {
    if (!selected) return;
    const project = selected;
    try {
      const result = await api.launchProject(project.id, slug);
      const label = actions.find((action) => action.slug === slug)?.label ?? slug;
      if (slug === "opencode") {
        toast = result.opencodeSession
          ? `Continuando sesión de OpenCode: ${project.name}`
          : `Nova sesión de OpenCode: ${project.name}`;
      } else {
        toast = `${label}: ${project.name}`;
      }
      await load();
    } catch (err) {
      error = errorMessage(err);
    }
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
      toast = "Proxecto actualizado";
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function archiveCurrent(): Promise<void> {
    if (!selected) return;
    const next = !selected.archived;
    const verb = next ? "Arquivar" : "Desarquivar";
    if (!confirm(`${verb} "${selected.name}"?`)) return;
    try {
      await api.archiveProject(selected.id, next);
      await load();
      toast = `${verb}: ${selected.name}`;
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function deleteCurrent(): Promise<void> {
    if (!selected) return;
    if (!confirm(`Borrar os metadatos de "${selected.name}"?\n\nA carpeta e os ficheiros NON se borran.`)) {
      return;
    }
    const name = selected.name;
    try {
      await api.deleteProject(selected.id);
      selectedId = null;
      await load();
      toast = `Metadatos borrados: ${name}`;
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function refreshCurrent(): Promise<void> {
    if (!selected) return;
    try {
      await api.refreshProject(selected.id);
      await load();
      toast = "Estado actualizado";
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

  function handleKey(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    const inField =
      target !== null &&
      (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.tagName === "SELECT");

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
      void load();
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
      void launch(selected.defaultActionSlug ?? "opencode");
      return;
    }
    if (["1", "2", "3", "4"].includes(event.key)) {
      const action = actions[Number(event.key) - 1];
      if (action) {
        event.preventDefault();
        void launch(action.slug);
      }
    }
  }

  onMount(() => {
    void load();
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
    if (!toast) return;
    const timeout = setTimeout(() => {
      toast = null;
    }, 3500);
    return () => clearTimeout(timeout);
  });
</script>

<svelte:window onkeydown={handleKey} />

<div class="app-shell">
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
        placeholder="Buscar proxectos, tags, notas…"
        aria-label="Buscar proxectos"
      />
      <kbd>Ctrl F</kbd>
    </div>

    <div class="toolbar-actions">
      <button class="btn" onclick={() => void load()} disabled={busy} title="Actualizar (Ctrl+R)">
        Actualizar
      </button>
      <button class="btn" onclick={() => void scan()} disabled={busy} title="Escanear as raíces configuradas">
        {busy ? "Escaneando…" : "Escanear"}
      </button>
      <button class="btn primary" onclick={() => void addProject()} disabled={busy} title="Engadir carpeta (Ctrl+N)">
        + Engadir
      </button>
    </div>
  </header>

  <div class="workspace">
    <Sidebar {projects} {filter} onFilter={(next) => (filter = next)} />

    <main class="list-pane" aria-label="Proxectos">
      {#if loading}
        <div class="skeleton-list" aria-label="Cargando">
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
          onLaunch={(slug) => void launch(slug)}
        />
      {/if}
    </main>

    {#if selected}
      {#key selected.id}
        <DetailPanel
          project={selected}
          {actions}
          onLaunch={(slug) => void launch(slug)}
          onSave={(patch) => saveProject(patch)}
          onArchive={() => void archiveCurrent()}
          onDelete={() => void deleteCurrent()}
          onRefresh={() => void refreshCurrent()}
        />
      {/key}
    {/if}
  </div>

  <footer class="statusbar">
    <span>{projects.filter((project) => !project.archived).length} proxectos</span>
    <span>{projects.filter((project) => project.kind !== "folder" && !project.archived).length} Git</span>
    <span>{projects.filter((project) => project.kind === "folder" && !project.archived).length} carpetas</span>
    {#if actions.length > 0}
      <span class="status-spacer"></span>
      <span>{actions.filter((action) => action.available).length}/{actions.length} accións dispoñibles</span>
    {/if}
  </footer>

  {#if toast}
    <div class="toast" role="status">{toast}</div>
  {/if}

  {#if error}
    <div class="error-banner" role="alert">
      <span>{error}</span>
      <button class="icon-button" onclick={() => (error = null)} aria-label="Pechar erro">×</button>
    </div>
  {/if}
</div>
