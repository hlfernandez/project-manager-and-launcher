<script lang="ts">
  import type { Project } from "../types";
  import { t, tp } from "../i18n/index.svelte";
  import { techBadge, techLabel } from "../tech";
  import { formatRelative } from "../utils";

  interface Props {
    projects: Project[];
    selectedId: number | null;
    onSelect: (id: number) => void;
    onLaunchDefault: (project: Project) => void;
  }

  let { projects, selectedId, onSelect, onLaunchDefault }: Props = $props();
</script>

<div class="project-list" role="listbox" aria-label={t("list.aria")}>
  {#each projects as project (project.id)}
    {@const badge = techBadge(project.tech, project.kind)}
    {@const badgeLabel = techLabel(project.tech, project.kind)}
    <button
      class="project-row"
      class:selected={project.id === selectedId}
      class:missing={!project.exists}
      data-project-id={project.id}
      role="option"
      aria-selected={project.id === selectedId}
      onclick={() => onSelect(project.id)}
      ondblclick={() => onLaunchDefault(project)}
    >
      <span
        class="tech-badge tech-{project.tech ?? "none"}"
        title={badgeLabel}
        aria-label={t("list.technology", { name: badgeLabel })}
      >
        {badge}
      </span>

      <span class="row-main">
        <span class="row-title">
          <span class="row-name">{project.name}</span>
          {#if project.favorite}
            <span class="row-star" aria-label={t("list.favorite")}>★</span>
          {/if}
          {#if !project.exists}
            <span class="missing-label">{t("list.missing")}</span>
          {/if}
        </span>
        <span class="row-path">{project.displayPath}</span>
      </span>

      <span class="row-meta">
        {#if project.git?.branch}
          <span class="branch-badge" title={t("list.currentBranch")}>{project.git.branch}</span>
        {/if}
        {#each project.tags.slice(0, 2) as tag (tag)}
          <span class="tag-chip">{tag}</span>
        {/each}
        {#if project.tags.length > 2}
          <span class="tag-chip">+{project.tags.length - 2}</span>
        {/if}
        <span class="row-time">{formatRelative(project.lastOpenedAt)}</span>
        {#if !project.exists}
          <span class="status-dot missing" title={t("list.pathMissing")}></span>
        {:else if (project.git?.dirtyCount ?? 0) > 0}
          <span class="status-dot dirty" title={tp("list.changes", project.git?.dirtyCount ?? 0)}></span>
        {:else if project.kind !== "folder"}
          <span class="status-dot clean" title={t("list.clean")}></span>
        {/if}
      </span>
    </button>
  {/each}
</div>
