<script lang="ts">
  import type { Project } from "../types";
  import { countTab, visibleTabs, type TabsConfig } from "../tabs";

  interface Props {
    projects: Project[];
    filter: string;
    tabs: TabsConfig;
    onFilter: (filter: string) => void;
    onOpenSettings: () => void;
  }

  let { projects, filter, tabs, onFilter, onOpenSettings }: Props = $props();

  const items = $derived(
    visibleTabs(tabs).map((tab) => ({
      ...tab,
      count: countTab(projects, tab.id, tabs),
    })),
  );
</script>

<aside class="sidebar">
  <div class="sidebar-head">
    <div class="sidebar-title">Catálogo</div>
    <button
      class="icon-button sidebar-settings"
      onclick={onOpenSettings}
      title="Configurar catálogo (Ctrl+,)"
      aria-label="Configurar catálogo"
    >
      ⚙
    </button>
  </div>
  <nav class="sidebar-nav" aria-label="Filtros">
    {#each items as item (item.id)}
      <button
        class="sidebar-item"
        class:active={filter === item.id}
        onclick={() => onFilter(item.id)}
        aria-current={filter === item.id ? "page" : undefined}
        title={item.custom && item.tags?.length ? `Tags: ${item.tags.join(", ")}` : undefined}
      >
        <span class="sidebar-label">
          {#if item.custom}
            <span class="sidebar-custom-mark" aria-hidden="true">#</span>
          {/if}
          {item.label}
        </span>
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
    <p><kbd>Ctrl</kbd>+<kbd>,</kbd> axustes</p>
  </div>
</aside>
