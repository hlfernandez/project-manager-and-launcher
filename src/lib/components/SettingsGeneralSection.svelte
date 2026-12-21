<script lang="ts">
  import { t, type LocalePreference } from "../i18n/index.svelte";
  import type { ThemePreference } from "../theme.svelte";

  interface Props {
    localeChoice: LocalePreference;
    themeChoice: ThemePreference;
    version: string;
  }

  let { localeChoice = $bindable(), themeChoice = $bindable(), version }: Props = $props();
</script>

<div class="settings-page settings-general-page">
  <div class="settings-page-head">
    <h3>{t("settings.general")}</h3>
    <p>{t("settings.generalHint")}</p>
  </div>

  <div class="settings-card">
    <label class="form-row">
      <span>{t("settings.language")}</span>
      <select bind:value={localeChoice}>
        <option value="gl">{t("settings.language.gl")}</option>
        <option value="en">{t("settings.language.en")}</option>
        <option value="system">{t("settings.language.system")}</option>
      </select>
    </label>
    <label class="form-row">
      <span>{t("settings.theme")}</span>
      <select bind:value={themeChoice}>
        <option value="system">{t("settings.theme.system")}</option>
        <option value="light">{t("settings.theme.light")}</option>
        <option value="dark">{t("settings.theme.dark")}</option>
      </select>
    </label>
    {#if version}
      <p class="version-line">Project Manager v{version}</p>
    {/if}
  </div>
</div>
