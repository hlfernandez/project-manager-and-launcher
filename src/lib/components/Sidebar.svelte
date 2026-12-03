<script lang="ts">
  import type { Project } from "../types";
  import { isRecent } from "../utils";

  interface Props {
    projects: Project[];
    filter: string;
    onFilter: (filter: string) => void;
  }

  let { projects, filter, onFilter }: Props = $props();

  type Item = {
    id: string;
    label: string;
    count: number;
  };

  const items = $derived.by(() => {
    const active = projects.filter((project) => !project.archived);
    const rows: Item[] = [
      { id: "all", label: "Todos", count: active.length },
      { id: "favorites", label: "Favoritos", count: active.filter((project) => project.favorite).length },
      { id: "recent", label: "Recientes", count: active.filter((project) => isRecent(project.lastOpenedAt)).length },
      { id: "git", label: "Git", count: active.filter((project) => project.kind !== "folder").length },
      { id: "folders", label: "Carpetas", count: active.filter((project) => project.kind === "folder").length },
      { id: "dirty", label: "Con cambios", count: active.filter((project) => (project.git?.dirtyCount ?? 0) > 0).length },
      { id: "missing", label: "Missing", count: active.filter((project) => !project.exists).length },
      { id: "archived", label: "Arquivados", count: projects.filter((project) => project.archived).length },
    ];
    return rows;
  });
</script>

<aside class="sidebar">
  <div class="sidebar-title">Catálogo</div>
  <nav class="sidebar-nav" aria-label="Filtros">
    {#each items as item (item.id)}
      <button
        class="sidebar-item"
        class:active={filter === item.id}
        onclick={() => onFilter(item.id)}
        aria-current={filter === item.id ? "page" : undefined}
      >
        <span>{item.label}</span>
        <span class="sidebar-count">{item.count}</span>
      </button>
    {/each}
  </nav>

  <div class="sidebar-foot">
    <div class="sidebar-title">Atallos</div>
    <p><kbd>Enter</kbd> abrir</p>
    <p><kbd>1</kbd>–<kbd>4</kbd> accións</p>
    <p><kbd>Ctrl</kbd>+<kbd>N</kbd> engadir</p>
    <p><kbd>Ctrl</kbd>+<kbd>R</kbd> actualizar</p>
  </div>
</aside>
