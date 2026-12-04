<script lang="ts">
  import { t } from "../i18n/index.svelte";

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
    <h2>{t("empty.noResults")}</h2>
    <p>{t("empty.noResultsHint")}</p>
  {:else}
    <h2>{t("empty.start")}</h2>
    <p>
      {t("empty.startHintPrefix")} <code>~/opt/git</code>{t("empty.startHintSuffix")}
    </p>
    <div class="empty-actions">
      <button class="btn primary" onclick={onAdd}>{t("empty.addFolder")}</button>
      <button class="btn" onclick={onScan} disabled={busy}>
        {busy ? t("toolbar.scanning") : t("empty.scan")}
      </button>
    </div>
  {/if}
</div>
