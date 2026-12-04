<script lang="ts">
  import type { Project } from "../types";
  import { t } from "../i18n/index.svelte";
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
      id: tab.id,
      label: tab.custom ? (tab.label ?? "") : tab.labelKey ? t(tab.labelKey) : "",
      custom: tab.custom,
      tags: tab.tags,
      count: countTab(projects, tab.id, tabs),
    })),
  );
</script>

<aside class="sidebar">
  <div class="sidebar-head">
    <div class="sidebar-title">{t("sidebar.catalog")}</div>
    <button
      class="icon-button sidebar-settings"
      onclick={onOpenSettings}
      title={t("sidebar.settingsTitle")}
      aria-label={t("sidebar.settingsLabel")}
    >
      ⚙
    </button>
  </div>
  <nav class="sidebar-nav" aria-label={t("sidebar.filters")}>
    {#each items as item (item.id)}
      <button
        class="sidebar-item"
        class:active={filter === item.id}
        onclick={() => onFilter(item.id)}
        aria-current={filter === item.id ? "page" : undefined}
        title={item.custom && item.tags?.length
          ? t("sidebar.tagsTooltip", { tags: item.tags.join(", ") })
          : undefined}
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
    <div class="sidebar-title">{t("sidebar.shortcuts")}</div>
    <p><kbd>Enter</kbd> {t("sidebar.shortcutOpen")}</p>
    <p><kbd>1</kbd>–<kbd>4</kbd> {t("sidebar.shortcutActions")}</p>
    <p><kbd>Ctrl</kbd>+<kbd>N</kbd> {t("sidebar.shortcutAdd")}</p>
    <p><kbd>Ctrl</kbd>+<kbd>R</kbd> {t("sidebar.shortcutRefresh")}</p>
    <p><kbd>Ctrl</kbd>+<kbd>,</kbd> {t("sidebar.shortcutSettings")}</p>
  </div>
</aside>
