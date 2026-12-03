<script lang="ts">
  import { untrack } from "svelte";
  import type { ActionView, Project } from "../types";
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
    actions: ActionView[];
    onLaunch: (slug: string) => void;
    onSave: (patch: Patch) => Promise<void>;
    onArchive: () => void;
    onDelete: () => void;
    onRefresh: () => void;
  }

  let { project, actions, onLaunch, onSave, onArchive, onDelete, onRefresh }: Props = $props();

  let name = $state(untrack(() => project.name));
  let notes = $state(untrack(() => project.notes));
  let tagsText = $state(untrack(() => project.tags.join(", ")));
  let favorite = $state(untrack(() => project.favorite));
  let defaultAction = $state(untrack(() => project.defaultActionSlug ?? ""));
  let saving = $state(false);
  let copied = $state(false);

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

<aside class="detail-panel" aria-label="Detalle do proxecto">
  <div class="detail-head">
    <button
      class="favorite-button"
      class:active={favorite}
      onclick={toggleFavorite}
      aria-label={favorite ? "Quitar dos favoritos" : "Engadir aos favoritos"}
      title={favorite ? "Quitar dos favoritos" : "Engadir aos favoritos"}
    >
      ★
    </button>
    <input
      class="name-input"
      bind:value={name}
      onblur={() => void save()}
      aria-label="Nome do proxecto"
    />
    <button class="icon-button" onclick={onRefresh} title="Actualizar estado" aria-label="Actualizar estado">
      ↻
    </button>
  </div>

  <div class="path-row">
    <code class="path-code" title={project.path}>{project.displayPath}</code>
    <button class="mini-button" onclick={() => void copyPath()}>
      {copied ? "copiado" : "copiar"}
    </button>
  </div>

  <div class="detail-badges">
    <span class="pill">{project.kind}</span>
    {#if project.tech}
      <span class="pill">{project.tech}</span>
    {/if}
    {#if project.git?.branch}
      <span class="pill accent">{project.git.branch}</span>
    {/if}
    {#if !project.exists}
      <span class="pill danger">ruta inexistente</span>
    {/if}
  </div>

  <section class="detail-section">
    <h3>Accións</h3>
    <div class="action-grid">
      {#each actions as action (action.slug)}
        <button
          class="action-button"
          class:unavailable={!action.available}
          disabled={!action.available}
          title={action.reason ?? action.argv.join(" ")}
          onclick={() => onLaunch(action.slug)}
        >
          <span class="action-label">{action.label}</span>
          <span class="action-kind">{action.kind === "terminal" ? "terminal" : "app"}</span>
        </button>
      {/each}
    </div>
    <label class="field-label" for="default-action">Acción por defecto</label>
    <select
      id="default-action"
      bind:value={defaultAction}
      onchange={() => void save()}
    >
      <option value="">Usar a acción global</option>
      {#each actions as action (action.slug)}
        <option value={action.slug}>{action.label}</option>
      {/each}
    </select>
  </section>

  <section class="detail-section">
    <h3>Git</h3>
    {#if project.kind === "folder"}
      <p class="muted">Esta carpeta non é un repositorio Git.</p>
    {:else if project.git}
      <dl class="git-grid">
        <dt>Rama</dt>
        <dd>{project.git.branch ?? "—"}</dd>
        <dt>Cambios</dt>
        <dd class:dirty-value={project.git.dirtyCount > 0}>{project.git.dirtyCount}</dd>
        <dt>Ahead / behind</dt>
        <dd>{project.git.ahead} / {project.git.behind}</dd>
        <dt>Último commit</dt>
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
      <p class="muted">Sen datos de Git.</p>
    {/if}
    {#if project.remoteUrl}
      <div class="remote-row">
        <span class="field-label">Remote</span>
        <code>{project.remoteUrl}</code>
      </div>
    {/if}
  </section>

  <section class="detail-section">
    <h3>Notas</h3>
    <textarea
      bind:value={notes}
      onblur={() => void save()}
      rows="5"
      placeholder="Notas persoais deste proxecto…"
      aria-label="Notas do proxecto"
    ></textarea>

    <label class="field-label" for="project-tags">Tags</label>
    <input
      id="project-tags"
      bind:value={tagsText}
      onblur={() => void save()}
      placeholder="python, docencia, web"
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
    <h3>Zona perigosa</h3>
    <div class="danger-actions">
      <button class="btn" onclick={onArchive}>
        {project.archived ? "Desarquivar" : "Arquivar"}
      </button>
      <button class="btn danger" onclick={onDelete}>Borrar metadatos</button>
    </div>
    <p class="muted small">Borrar metadatos non borra a carpeta nin os ficheiros.</p>
  </section>

  <div class="detail-foot">
    <span>Aberto {project.openCount} veces</span>
    <span>{formatRelative(project.lastOpenedAt)}</span>
  </div>
</aside>
