<script lang="ts">
  import { untrack } from "svelte";
  import type { Project } from "../types";
  import { t, tp } from "../i18n/index.svelte";
  import { techLabel } from "../tech";
  import { formatRelative, parseTags } from "../utils";

  type Patch = {
    name: string;
    notes: string;
    favorite: boolean;
    defaultActionSlug: string;
    tags: string[];
  };

  interface Props {
    project: Project;
    onLaunch: (slug: string) => void;
    onSave: (patch: Patch) => Promise<void>;
    onArchive: () => void;
    onDelete: () => void;
    onRefresh: () => void;
    onConfigureActions: () => void;
    onConfigureUrls: () => void;
  }

  let {
    project,
    onLaunch,
    onSave,
    onArchive,
    onDelete,
    onRefresh,
    onConfigureActions,
    onConfigureUrls,
  }: Props = $props();

  let name = $state(untrack(() => project.name));
  let notes = $state(untrack(() => project.notes));
  let tagsText = $state(untrack(() => project.tags.join(", ")));
  let favorite = $state(untrack(() => project.favorite));
  let defaultAction = $state(
    untrack(() => {
      const slug = project.defaultActionSlug ?? "";
      return slug && project.actions.some((action) => action.slug === slug && action.visible)
        ? slug
        : "";
    }),
  );
  let saving = $state(false);
  let copied = $state(false);

  const visibleActions = $derived(project.actions.filter((action) => action.visible));

  $effect(() => {
    if (defaultAction && !visibleActions.some((action) => action.slug === defaultAction)) {
      defaultAction = "";
    }
  });

  function kindLabel(kind: Project["kind"]): string {
    switch (kind) {
      case "git":
        return t("detail.kind.git");
      case "git-bare":
        return t("detail.kind.gitBare");
      case "folder":
        return t("detail.kind.folder");
    }
  }

  async function save(): Promise<void> {
    if (saving) return;
    saving = true;
    try {
      await onSave({
        name,
        notes,
        favorite,
        defaultActionSlug: defaultAction,
        tags: parseTags(tagsText),
      });
    } finally {
      saving = false;
    }
  }

  async function copyPath(): Promise<void> {
    try {
      await navigator.clipboard.writeText(project.path);
      copied = true;
      setTimeout(() => {
        copied = false;
      }, 1500);
    } catch {
      // O clipboard pode estar bloqueado polo webview.
    }
  }

  function toggleFavorite(): void {
    favorite = !favorite;
    void save();
  }
</script>

<aside class="detail-panel" aria-label={t("detail.aria")}>
  <div class="detail-head">
    <button
      class="favorite-button"
      class:active={favorite}
      onclick={toggleFavorite}
      aria-label={favorite ? t("detail.removeFavorite") : t("detail.addFavorite")}
      title={favorite ? t("detail.removeFavorite") : t("detail.addFavorite")}
    >
      ★
    </button>
    <input
      class="name-input"
      bind:value={name}
      onblur={() => void save()}
      aria-label={t("detail.projectName")}
    />
    <button class="icon-button" onclick={onRefresh} title={t("detail.refresh")} aria-label={t("detail.refresh")}>
      ↻
    </button>
  </div>

  <div class="path-row">
    <code class="path-code" title={project.path}>{project.displayPath}</code>
    <button class="mini-button" onclick={() => void copyPath()}>
      {copied ? t("detail.copied") : t("detail.copy")}
    </button>
  </div>

  <div class="detail-badges">
    <span class="pill">{kindLabel(project.kind)}</span>
    {#if project.tech}
      <span class="pill">{techLabel(project.tech, project.kind)}</span>
    {/if}
    {#if project.git?.branch}
      <span class="pill accent">{project.git.branch}</span>
    {/if}
    {#if !project.exists}
      <span class="pill danger">{t("detail.pathMissing")}</span>
    {/if}
  </div>

  <section class="detail-section">
    <div class="section-head">
      <h3>{t("detail.actions")}</h3>
      <button class="mini-button" onclick={onConfigureActions}>
        {t("detail.configureActions")}
      </button>
    </div>
    {#if visibleActions.length > 0}
      <div class="action-grid">
        {#each visibleActions as action (action.slug)}
          <button
            class="action-button"
            class:unavailable={!action.available}
            disabled={!action.available}
            title={action.reason ?? action.argv.join(" ")}
            onclick={() => onLaunch(action.slug)}
          >
            <span class="action-label">{action.label}</span>
            <span class="action-kind">
              {action.kind === "terminal" ? t("detail.actionKindTerminal") : t("detail.actionKindApp")}
              {#if action.shortcut} · {action.shortcut}{/if}
              {#if action.source === "project-pack" && action.packName}
                · {action.packName}
              {/if}
            </span>
          </button>
        {/each}
      </div>
    {:else}
      <p class="muted">{t("detail.noVisibleActions")}</p>
    {/if}
    <label class="field-label" for="default-action">{t("detail.defaultAction")}</label>
    <select
      id="default-action"
      bind:value={defaultAction}
      onchange={() => void save()}
    >
      <option value="">{t("detail.useGlobalAction")}</option>
      {#each visibleActions as action (action.slug)}
        <option value={action.slug}>{action.label}</option>
      {/each}
    </select>
  </section>

  <section class="detail-section">
    <h3>{t("detail.git")}</h3>
    {#if project.kind === "folder"}
      <p class="muted">{t("detail.notGit")}</p>
    {:else if project.git}
      <dl class="git-grid">
        <dt>{t("detail.branch")}</dt>
        <dd>{project.git.branch ?? "—"}</dd>
        <dt>{t("detail.changes")}</dt>
        <dd class:dirty-value={project.git.dirtyCount > 0}>{project.git.dirtyCount}</dd>
        <dt>{t("detail.aheadBehind")}</dt>
        <dd>{project.git.ahead} / {project.git.behind}</dd>
        <dt>{t("detail.lastCommit")}</dt>
        <dd title={project.git.lastCommitSubject ?? ""}>
          {project.git.lastCommitSubject ?? "—"}
          {#if project.git.lastCommitAt}
            <span class="muted">({formatRelative(project.git.lastCommitAt)})</span>
          {/if}
        </dd>
      </dl>
      {#if project.git.error}
        <p class="danger-text">{project.git.error}</p>
      {/if}
    {:else}
      <p class="muted">{t("detail.noGitData")}</p>
    {/if}
    {#if project.remoteUrl}
      <div class="remote-row">
        <span class="field-label">{t("detail.remote")}</span>
        <code>{project.remoteUrl}</code>
      </div>
    {/if}
  </section>

  <section class="detail-section">
    <div class="section-head">
      <h3>{t("detail.urls")}</h3>
      <button class="mini-button" onclick={onConfigureUrls}>
        {t("detail.configureUrls")}
      </button>
    </div>
    {#if project.urls.length > 0}
      <div class="url-list">
        {#each project.urls as entry (entry.key)}
          <div class="url-row">
            <span class="url-label">{entry.label}</span>
            <code class="url-value" title={entry.url}>{entry.url}</code>
          </div>
        {/each}
      </div>
    {:else}
      <p class="muted small">{t("detail.noUrls")}</p>
    {/if}
  </section>

  <section class="detail-section">
    <h3>{t("detail.notes")}</h3>
    <textarea
      bind:value={notes}
      onblur={() => void save()}
      rows="5"
      placeholder={t("detail.notesPlaceholder")}
      aria-label={t("detail.notesLabel")}
    ></textarea>

    <label class="field-label" for="project-tags">{t("detail.tags")}</label>
    <input
      id="project-tags"
      bind:value={tagsText}
      onblur={() => void save()}
      placeholder={t("detail.tagsPlaceholder")}
    />
    {#if project.tags.length > 0}
      <div class="tag-list">
        {#each project.tags as tag (tag)}
          <span class="tag-chip">{tag}</span>
        {/each}
      </div>
    {/if}
  </section>

  <section class="detail-section danger-zone">
    <h3>{t("detail.dangerZone")}</h3>
    <div class="danger-actions">
      <button class="btn" onclick={onArchive}>
        {project.archived ? t("detail.unarchive") : t("detail.archive")}
      </button>
      <button class="btn danger" onclick={onDelete}>{t("detail.deleteMetadata")}</button>
    </div>
    <p class="muted small">{t("detail.deleteWarning")}</p>
  </section>

  <div class="detail-foot">
    <span>{tp("detail.opened", project.openCount)}</span>
    <span>{formatRelative(project.lastOpenedAt)}</span>
  </div>
</aside>
