<script lang="ts">
  import type { Project } from "../types";
  import { t } from "../i18n/index.svelte";
  import {
    FIXED_TABS,
    allProjectTags,
    newCustomTabId,
    type CustomTab,
    type FixedTabId,
    type TagMatch,
  } from "../tabs";
  import { normalize, parseTags } from "../utils";

  interface Props {
    hidden: FixedTabId[];
    order: FixedTabId[];
    custom: CustomTab[];
    projects: Project[];
    editingId: string | null;
  }

  let {
    hidden = $bindable(),
    order = $bindable(),
    custom = $bindable(),
    projects,
    editingId = $bindable(),
  }: Props = $props();

  let formLabel = $state("");
  let formTags = $state("");
  let formMatch = $state<TagMatch>("any");
  let formError = $state<string | null>(null);

  const allTags = $derived(allProjectTags(projects));
  const selectedTags = $derived(parseTags(formTags));

  function isVisible(id: FixedTabId): boolean {
    return !hidden.includes(id);
  }

  function toggleFixed(id: FixedTabId, visible: boolean): void {
    if (id === "all") return;
    hidden = visible ? hidden.filter((item) => item !== id) : [...hidden, id];
  }

  function moveFixed(index: number, delta: number): void {
    const target = index + delta;
    if (index < 0 || index >= order.length || target < 0 || target >= order.length) return;
    if (order[index] === "all" || order[target] === "all") return;
    const next = [...order];
    [next[index], next[target]] = [next[target], next[index]];
    order = next;
  }

  function toggleTag(tag: string): void {
    const current = parseTags(formTags);
    const key = normalize(tag);
    const exists = current.some((item) => normalize(item) === key);
    const next = exists ? current.filter((item) => normalize(item) !== key) : [...current, tag];
    formTags = next.join(", ");
  }

  function isTagSelected(tag: string): boolean {
    const key = normalize(tag);
    return selectedTags.some((item) => normalize(item) === key);
  }

  function resetForm(): void {
    editingId = null;
    formLabel = "";
    formTags = "";
    formMatch = "any";
    formError = null;
  }

  function editCustom(tab: CustomTab): void {
    editingId = tab.id;
    formLabel = tab.label;
    formTags = tab.tags.join(", ");
    formMatch = tab.match;
    formError = null;
  }

  function submitCustom(): void {
    const label = formLabel.trim();
    const tags = parseTags(formTags);
    if (!label) {
      formError = t("settings.errorName");
      return;
    }
    if (tags.length === 0) {
      formError = t("settings.errorTags");
      return;
    }
    const key = normalize(label);
    if (custom.some((tab) => tab.id !== editingId && normalize(tab.label) === key)) {
      formError = t("settings.errorDuplicate");
      return;
    }

    if (editingId) {
      custom = custom.map((tab) =>
        tab.id === editingId ? { ...tab, label, tags, match: formMatch } : tab,
      );
    } else {
      custom = [...custom, { id: newCustomTabId(), label, tags, match: formMatch }];
    }
    resetForm();
  }

  function removeCustom(tab: CustomTab): void {
    if (!confirm(t("settings.confirmDelete", { label: tab.label }))) return;
    custom = custom.filter((item) => item.id !== tab.id);
    if (editingId === tab.id) resetForm();
  }

  function moveCustom(index: number, delta: number): void {
    const target = index + delta;
    if (index < 0 || index >= custom.length || target < 0 || target >= custom.length) return;
    const next = [...custom];
    [next[index], next[target]] = [next[target], next[index]];
    custom = next;
  }
</script>

<div class="settings-page">
  <div class="settings-page-head">
    <h3>{t("settings.catalog")}</h3>
  </div>

  <div class="settings-catalog-grid">
    <section class="settings-card">
      <h4>{t("settings.fixedTabs")}</h4>
      <p class="modal-hint">{t("settings.fixedHint")}</p>
      <div class="fixed-tab-list">
        {#each order as id, index (id)}
          {@const definition = FIXED_TABS.find((tab) => tab.id === id)}
          {#if definition}
            {@const label = t(definition.labelKey)}
            <div class="fixed-tab-row">
              <input
                type="checkbox"
                checked={id === "all" || isVisible(id)}
                disabled={id === "all"}
                onchange={(event) => toggleFixed(id, event.currentTarget.checked)}
                aria-label={t("settings.showTab", { label })}
              />
              <span class="fixed-tab-name">{label}</span>
              {#if id === "all"}
                <span class="match-badge">{t("settings.fixed")}</span>
              {:else}
                <span class="order-buttons">
                  <button
                    class="order-button"
                    onclick={() => moveFixed(index, -1)}
                    disabled={index <= 1}
                    aria-label={t("settings.moveUpTab", { label })}
                    title={t("settings.moveUpTab", { label })}
                  >↑</button>
                  <button
                    class="order-button"
                    onclick={() => moveFixed(index, 1)}
                    disabled={index === 0 || index === order.length - 1}
                    aria-label={t("settings.moveDownTab", { label })}
                    title={t("settings.moveDownTab", { label })}
                  >↓</button>
                </span>
              {/if}
            </div>
          {/if}
        {/each}
      </div>
    </section>

    <section class="settings-card">
      <h4>{t("settings.customTabs")}</h4>
      <p class="modal-hint">{t("settings.customHint")}</p>

      {#if custom.length > 0}
        <div class="custom-tab-list">
          {#each custom as tab, index (tab.id)}
            <div class="custom-tab-row">
              <div class="custom-tab-info">
                <div class="custom-tab-name">{tab.label}</div>
                <div class="custom-tab-meta">
                  {#each tab.tags as tag (tag)}
                    <span class="tag-chip">{tag}</span>
                  {/each}
                  <span class="match-badge">
                    {tab.match === "all" ? t("settings.matchAll") : t("settings.matchAny")}
                  </span>
                </div>
              </div>
              <span class="order-buttons">
                <button
                  class="order-button"
                  onclick={() => moveCustom(index, -1)}
                  disabled={index === 0}
                  aria-label={t("settings.moveUpTab", { label: tab.label })}
                  title={t("settings.moveUpTab", { label: tab.label })}
                >↑</button>
                <button
                  class="order-button"
                  onclick={() => moveCustom(index, 1)}
                  disabled={index === custom.length - 1}
                  aria-label={t("settings.moveDownTab", { label: tab.label })}
                  title={t("settings.moveDownTab", { label: tab.label })}
                >↓</button>
              </span>
              <button class="mini-button" onclick={() => editCustom(tab)}>{t("common.edit")}</button>
              <button class="mini-button" onclick={() => removeCustom(tab)}>{t("common.delete")}</button>
            </div>
          {/each}
        </div>
      {:else}
        <p class="muted small">{t("settings.noCustom")}</p>
      {/if}

      <div class="custom-form">
        <h4>{editingId ? t("settings.editTab") : t("settings.newTab")}</h4>
        <label class="form-row">
          <span>{t("settings.name")}</span>
          <input bind:value={formLabel} placeholder={t("settings.namePlaceholder")} />
        </label>
        <label class="form-row">
          <span>{t("settings.tags")}</span>
          <input bind:value={formTags} placeholder={t("settings.tagsPlaceholder")} />
        </label>
        {#if allTags.length > 0}
          <div class="tag-suggestions" aria-label={t("settings.existingTags")}>
            {#each allTags as tag (tag)}
              <button
                type="button"
                class="tag-suggestion"
                class:selected={isTagSelected(tag)}
                onclick={() => toggleTag(tag)}
                aria-pressed={isTagSelected(tag)}
              >
                {tag}
              </button>
            {/each}
          </div>
        {/if}
        <label class="form-row">
          <span>{t("settings.match")}</span>
          <select bind:value={formMatch}>
            <option value="any">{t("settings.matchAnyOption")}</option>
            <option value="all">{t("settings.matchAllOption")}</option>
          </select>
        </label>
        {#if formError}
          <p class="form-error" role="alert">{formError}</p>
        {/if}
        <div class="form-actions">
          <button class="btn primary" onclick={submitCustom}>
            {editingId ? t("settings.saveTab") : t("settings.addTab")}
          </button>
          {#if editingId}
            <button class="btn" onclick={resetForm}>{t("settings.cancelEdit")}</button>
          {/if}
        </div>
      </div>
    </section>
  </div>
</div>
