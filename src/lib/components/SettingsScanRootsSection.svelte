<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "../i18n/index.svelte";
  import type { ScanRootDraft } from "../settings";

  interface Props {
    scanRoots: ScanRootDraft[];
  }

  let { scanRoots = $bindable() }: Props = $props();
  let error = $state<string | null>(null);

  async function addRoot(): Promise<void> {
    error = null;
    try {
      const picked = await open({
        directory: true,
        multiple: false,
        title: t("settings.addScanRoot"),
      });
      if (typeof picked !== "string") return;
      if (scanRoots.some((root) => root.path === picked)) {
        error = t("settings.scanRootDuplicate");
        return;
      }
      scanRoots = [
        ...scanRoots,
        { path: picked, displayPath: picked, maxDepth: 3, enabled: true },
      ];
    } catch (err) {
      error = String(err);
    }
  }

  function removeAt(index: number): void {
    scanRoots = scanRoots.filter((_, current) => current !== index);
  }
</script>

<div class="settings-page">
  <div class="settings-page-head settings-page-head-row">
    <div>
      <h3>{t("settings.scanRoots")}</h3>
      <p>{t("settings.scanRootsHint")}</p>
    </div>
    <button class="btn" onclick={() => void addRoot()}>{t("settings.addScanRoot")}</button>
  </div>

  <div class="settings-card">
    {#if scanRoots.length > 0}
      <div class="scan-root-list">
        {#each scanRoots as root, index (root.path)}
          <div class="scan-root-row">
            <input
              type="checkbox"
              bind:checked={root.enabled}
              aria-label={`${t("settings.showAction")} ${root.displayPath}`}
            />
            <span class="scan-root-path" title={root.path}>{root.displayPath}</span>
            <label class="scan-root-depth">
              <span>{t("settings.scanDepth")}</span>
              <select bind:value={root.maxDepth}>
                {#each [1, 2, 3, 4, 5, 6] as depth (depth)}
                  <option value={depth}>{depth}</option>
                {/each}
              </select>
            </label>
            <button
              class="mini-button"
              onclick={() => removeAt(index)}
              aria-label={`${t("settings.removeScanRoot")}: ${root.displayPath}`}
              title={t("settings.removeScanRoot")}
            >×</button>
          </div>
        {/each}
      </div>
    {:else}
      <p class="muted small">{t("settings.noScanRoots")}</p>
    {/if}
    {#if error}
      <p class="form-error" role="alert">{error}</p>
    {/if}
  </div>
</div>
