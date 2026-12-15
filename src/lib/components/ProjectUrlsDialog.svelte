<script lang="ts">
  import { untrack } from "svelte";
  import type { Project, ProjectUrl } from "../types";
  import { t } from "../i18n/index.svelte";
  import { normalize } from "../utils";

  interface Props {
    project: Project;
    onSave: (urls: ProjectUrl[]) => Promise<boolean>;
    onClose: () => void;
  }

  let { project, onSave, onClose }: Props = $props();

  let urls = $state<ProjectUrl[]>(
    untrack(() => project.urls.map((entry) => ({ ...entry }))),
  );
  let error = $state<string | null>(null);
  let saving = $state(false);

  function slugify(value: string): string {
    return (
      normalize(value)
        .replace(/[^a-z0-9]+/g, "-")
        .replace(/^-+|-+$/g, "") || "url"
    );
  }

  function uniqueKey(base: string): string {
    let key = base;
    let index = 2;
    while (urls.some((entry) => entry.key === key)) {
      key = `${base}-${index}`;
      index += 1;
    }
    return key;
  }

  function addUrl(key: string, label: string): void {
    if (urls.some((entry) => entry.key === key)) return;
    urls = [...urls, { key, label, url: "" }];
  }

  function addCustom(): void {
    const key = uniqueKey("url");
    urls = [...urls, { key, label: t("projectUrls.customLabel"), url: "" }];
  }

  function removeAt(index: number): void {
    urls = urls.filter((_, current) => current !== index);
  }

  async function save(): Promise<void> {
    if (saving) return;
    error = null;

    const keys = new Set<string>();
    for (const entry of urls) {
      entry.key = entry.key.trim().toLocaleLowerCase();
      entry.label = entry.label.trim();
      entry.url = entry.url.trim();

      if (!/^[a-z0-9][a-z0-9_-]*$/.test(entry.key)) {
        error = t("projectUrls.errorKey");
        return;
      }
      if (keys.has(entry.key)) {
        error = t("projectUrls.errorDuplicate");
        return;
      }
      keys.add(entry.key);

      if (!entry.label) {
        error = t("projectUrls.errorLabel");
        return;
      }
      if (!/^[a-z][a-z0-9+.-]*:/i.test(entry.url) || /\s/.test(entry.url)) {
        error = t("projectUrls.errorUrl");
        return;
      }
    }

    saving = true;
    try {
      await onSave(urls);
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
  <div class="modal" role="dialog" aria-modal="true" aria-labelledby="project-urls-title">
    <header class="modal-head">
      <h2 id="project-urls-title">{t("projectUrls.title")}</h2>
      <button
        class="icon-button"
        onclick={onClose}
        aria-label={t("settings.close")}
        title={t("settings.close")}
      >×</button>
    </header>

    <div class="modal-body">
      <section class="modal-section">
        <p class="modal-hint">{t("projectUrls.hint")}</p>

        <div class="form-actions">
          <button class="btn" onclick={() => addUrl("remote", t("projectUrls.remote"))}>
            {t("projectUrls.addRemote")}
          </button>
          <button class="btn" onclick={() => addUrl("local", t("projectUrls.local"))}>
            {t("projectUrls.addLocal")}
          </button>
          <button class="btn" onclick={addCustom}>{t("projectUrls.addCustom")}</button>
        </div>

        {#if urls.length > 0}
          <div class="url-edit-list">
            {#each urls as entry, index (index)}
              <div class="url-edit-row">
                <label class="form-row">
                  <span>{t("projectUrls.label")}</span>
                  <input bind:value={entry.label} placeholder={t("projectUrls.labelPlaceholder")} />
                </label>
                <label class="form-row url-key-field">
                  <span>{t("projectUrls.key")}</span>
                  <input bind:value={entry.key} placeholder="remote" />
                  <span class="url-placeholder">{`{url:${entry.key || "clave"}}`}</span>
                </label>
                <label class="form-row url-value-field">
                  <span>{t("projectUrls.url")}</span>
                  <input bind:value={entry.url} placeholder="https://…" />
                </label>
                <button
                  class="mini-button url-remove"
                  onclick={() => removeAt(index)}
                  title={t("projectUrls.remove")}
                  aria-label={t("projectUrls.remove")}
                >×</button>
              </div>
            {/each}
          </div>
        {:else}
          <p class="muted small">{t("projectUrls.empty")}</p>
        {/if}

        {#if error}
          <p class="form-error" role="alert">{error}</p>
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
