<script lang="ts">
  import { untrack } from "svelte";
  import type { Project } from "../types";
  import { t } from "../i18n/index.svelte";

  interface Props {
    project: Project;
    onSave: (hidden: string[]) => Promise<boolean>;
    onClose: () => void;
  }

  let { project, onSave, onClose }: Props = $props();

  let hidden = $state<string[]>(
    untrack(() =>
      project.actions
        .filter((action) => action.enabled && !action.visible)
        .map((action) => action.slug),
    ),
  );
  let saving = $state(false);

  const visibleActions = $derived(project.actions.filter((action) => action.enabled));

  function isShown(slug: string): boolean {
    return !hidden.includes(slug);
  }

  function toggle(slug: string, shown: boolean): void {
    hidden = shown ? hidden.filter((item) => item !== slug) : [...hidden, slug];
  }

  async function save(): Promise<void> {
    if (saving) return;
    saving = true;
    try {
      await onSave(hidden);
    } finally {
      saving = false;
    }
  }
</script>

<div
  class="modal-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onClose();
  }}
>
  <div class="modal" role="dialog" aria-modal="true" aria-labelledby="project-actions-title">
    <header class="modal-head">
      <h2 id="project-actions-title">{t("projectActions.title")}</h2>
      <button
        class="icon-button"
        onclick={onClose}
        aria-label={t("settings.close")}
        title={t("settings.close")}
      >×</button>
    </header>

    <div class="modal-body">
      <section class="modal-section">
        <p class="modal-hint">{t("projectActions.hint")}</p>
        {#if visibleActions.length > 0}
          <div class="fixed-tab-list">
            {#each visibleActions as action (action.slug)}
              <div class="fixed-tab-row">
                <input
                  type="checkbox"
                  checked={isShown(action.slug)}
                  onchange={(event) => toggle(action.slug, event.currentTarget.checked)}
                  aria-label={`${t("settings.showAction")} ${action.label}`}
                />
                <span class="fixed-tab-name">
                  {action.label}
                  {#if action.shortcut}
                    <span class="match-badge"> · {action.shortcut}</span>
                  {/if}
                </span>
              </div>
            {/each}
          </div>
        {:else}
          <p class="muted small">{t("detail.noVisibleActions")}</p>
        {/if}
      </section>
    </div>

    <footer class="modal-foot">
      <button class="btn" onclick={onClose} disabled={saving}>{t("settings.cancel")}</button>
      <button class="btn primary" onclick={() => void save()} disabled={saving}>
        {saving ? t("settings.saving") : t("settings.save")}
      </button>
    </footer>
  </div>
</div>
