<script lang="ts">
  interface Props {
    hasProjects: boolean;
    busy: boolean;
    onAdd: () => void;
    onScan: () => void;
  }

  let { hasProjects, busy, onAdd, onScan }: Props = $props();
</script>

<div class="empty-state">
  <div class="empty-icon" aria-hidden="true">
    <svg viewBox="0 0 24 24">
      <path d="M3 7a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />
    </svg>
  </div>

  {#if hasProjects}
    <h2>Non hai resultados</h2>
    <p>Proba con outro filtro ou limpa a busca.</p>
  {:else}
    <h2>Comeza o catálogo</h2>
    <p>
      Engade unha carpeta ou escanea <code>~/opt/git</code>. Os proxectos Git
      detéctanse automaticamente.
    </p>
    <div class="empty-actions">
      <button class="btn primary" onclick={onAdd}>Engadir carpeta</button>
      <button class="btn" onclick={onScan} disabled={busy}>
        {busy ? "Escaneando…" : "Escanear ~/opt/git"}
      </button>
    </div>
  {/if}
</div>
