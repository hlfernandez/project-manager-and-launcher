<script lang="ts">
  import { untrack } from "svelte";
  import type { Project, ProjectActionPack } from "../types";
  import { t } from "../i18n/index.svelte";

  interface Props {
    project: Project;
    onSave: (hidden: string[]) => Promise<boolean>;
    onTogglePack: (packId: string, enabled: boolean) => Promise<boolean>;
    onReloadPacks: () => Promise<boolean>;
    onClose: () => void;
  }

  let { project, onSave, onTogglePack, onReloadPacks, onClose }: Props = $props();

  let hidden = $state<string[]>(
    untrack(() =>
      project.actions
        .filter(
          (action) =>
            action.enabled && !action.visible && action.source !== "project-pack",
        )
        .map((action) => action.slug),
    ),
  );
  let saving = $state(false);
  let togglingPack = $state<string | null>(null);
  let reloading = $state(false);

  const visibleActions = $derived(
    project.actions.filter((action) => action.enabled && action.source !== "project-pack"),
  );

  function isShown(slug: string): boolean {
    return !hidden.includes(slug);
  }

  function toggle(slug: string, shown: boolean): void {
    hidden = shown ? hidden.filter((item) => item !== slug) : [...hidden, slug];
  }

  async function togglePack(pack: ProjectActionPack, enabled: boolean): Promise<void> {
    if (togglingPack) return;
    togglingPack = pack.id;
    try {
      await onTogglePack(pack.id, enabled);
    } finally {
      togglingPack = null;
    }
  }

  async function reloadPacks(): Promise<void> {
    if (reloading) return;
    reloading = true;
    try {
      await onReloadPacks();
    } finally {
      reloading = false;
    }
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

      <section class="modal-section">
        <div class="section-head">
          <h3>{t("projectActions.packs")}</h3>
          <button class="mini-button" onclick={() => void reloadPacks()} disabled={reloading}>
            {reloading ? t("toolbar.refreshing") : t("projectActions.reloadPacks")}
          </button>
        </div>
        <p class="modal-hint">{t("projectActions.packsHint")}</p>
        {#if project.packs.length > 0}
          <div class="fixed-tab-list">
            {#each project.packs as pack (pack.id)}
              <div class="fixed-tab-row">
                <input
                  type="checkbox"
                  checked={pack.enabled}
                  disabled={togglingPack !== null}
                  onchange={(event) => void togglePack(pack, event.currentTarget.checked)}
                  aria-label={`${t("projectActions.enablePack")} ${pack.name}`}
                />
                <span class="fixed-tab-name">
                  {pack.name}
                  {#if pack.version}
                    <span class="match-badge"> · {pack.version}</span>
                  {/if}
                  <span class="match-badge">
                    · {t("projectActions.actionCount", { count: pack.actionCount })}
                  </span>
                </span>
              </div>
              {#if pack.error}
                <p class="form-error">{pack.error}</p>
              {/if}
            {/each}
          </div>
        {:else}
          <p class="muted small">{t("projectActions.noPacks")}</p>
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
