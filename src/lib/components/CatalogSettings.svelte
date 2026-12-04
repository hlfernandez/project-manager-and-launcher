<script lang="ts">
  import { untrack } from "svelte";
  import type { Project } from "../types";
  import {
    FIXED_TABS,
    allProjectTags,
    newCustomTabId,
    type CustomTab,
    type FixedTabId,
    type TabsConfig,
    type TagMatch,
  } from "../tabs";
  import { normalize, parseTags } from "../utils";

  interface Props {
    config: TabsConfig;
    projects: Project[];
    onSave: (config: TabsConfig) => Promise<boolean>;
    onClose: () => void;
  }

  let { config, projects, onSave, onClose }: Props = $props();

  let hidden = $state<FixedTabId[]>(untrack(() => [...config.hidden]));
  let order = $state<FixedTabId[]>(untrack(() => [...config.order]));
  let custom = $state<CustomTab[]>(
    untrack(() => config.custom.map((tab) => ({ ...tab, tags: [...tab.tags] }))),
  );

  let editingId = $state<string | null>(null);
  let formLabel = $state("");
  let formTags = $state("");
  let formMatch = $state<TagMatch>("any");
  let formError = $state<string | null>(null);
  let saving = $state(false);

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
      formError = "Indica un nome para a pestana.";
      return;
    }
    if (tags.length === 0) {
      formError = "Elixe polo menos unha tag.";
      return;
    }
    const key = normalize(label);
    if (custom.some((tab) => tab.id !== editingId && normalize(tab.label) === key)) {
      formError = "Xa existe unha pestana con ese nome.";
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
    if (!confirm(`Borrar a pestana "${tab.label}"?`)) return;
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

  async function save(): Promise<void> {
    if (saving) return;
    if (editingId) {
      formError = "Garda ou cancela a edición da pestana antes de pechar.";
      return;
    }
    saving = true;
    try {
      await onSave({ hidden, order, custom });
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
  <div class="modal" role="dialog" aria-modal="true" aria-labelledby="catalog-settings-title">
    <header class="modal-head">
      <h2 id="catalog-settings-title">Configurar catálogo</h2>
      <button class="icon-button" onclick={onClose} aria-label="Pechar" title="Pechar">×</button>
    </header>

    <div class="modal-body">
      <section class="modal-section">
        <h3>Pestanas fixas</h3>
        <p class="modal-hint">
          Elixe cales se amosan e a súa orde. «Todos» está sempre dispoñible.
        </p>
        <div class="fixed-tab-list">
          {#each order as id, index (id)}
            {@const definition = FIXED_TABS.find((tab) => tab.id === id)}
            {#if definition}
              <div class="fixed-tab-row">
                <input
                  type="checkbox"
                  checked={id === "all" || isVisible(id)}
                  disabled={id === "all"}
                  onchange={(event) => toggleFixed(id, event.currentTarget.checked)}
                  aria-label={`Amosar ${definition.label}`}
                />
                <span class="fixed-tab-name">{definition.label}</span>
                {#if id === "all"}
                  <span class="match-badge">fixa</span>
                {:else}
                  <span class="order-buttons">
                    <button
                      class="order-button"
                      onclick={() => moveFixed(index, -1)}
                      disabled={index <= 1}
                      aria-label={`Subir ${definition.label}`}
                      title="Subir"
                    >↑</button>
                    <button
                      class="order-button"
                      onclick={() => moveFixed(index, 1)}
                      disabled={index === 0 || index === order.length - 1}
                      aria-label={`Baixar ${definition.label}`}
                      title="Baixar"
                    >↓</button>
                  </span>
                {/if}
              </div>
            {/if}
          {/each}
        </div>
      </section>

      <section class="modal-section">
        <h3>Pestanas personalizadas</h3>
        <p class="modal-hint">
          Crea pestanas a partir das tags dos proxectos. Só se amosan proxectos activos.
        </p>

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
                      {tab.match === "all" ? "todas" : "calquera"}
                    </span>
                  </div>
                </div>
                <span class="order-buttons">
                  <button
                    class="order-button"
                    onclick={() => moveCustom(index, -1)}
                    disabled={index === 0}
                    aria-label={`Subir ${tab.label}`}
                    title="Subir"
                  >↑</button>
                  <button
                    class="order-button"
                    onclick={() => moveCustom(index, 1)}
                    disabled={index === custom.length - 1}
                    aria-label={`Baixar ${tab.label}`}
                    title="Baixar"
                  >↓</button>
                </span>
                <button class="mini-button" onclick={() => editCustom(tab)}>editar</button>
                <button class="mini-button" onclick={() => removeCustom(tab)}>borrar</button>
              </div>
            {/each}
          </div>
        {:else}
          <p class="muted small">Aínda non hai pestanas personalizadas.</p>
        {/if}

        <div class="custom-form">
          <h4>{editingId ? "Editar pestana" : "Nova pestana"}</h4>
          <label class="form-row">
            <span>Nome</span>
            <input bind:value={formLabel} placeholder="Ex.: Python web" />
          </label>
          <label class="form-row">
            <span>Tags (separadas por comas)</span>
            <input bind:value={formTags} placeholder="python, web" />
          </label>
          {#if allTags.length > 0}
            <div class="tag-suggestions" aria-label="Tags existentes">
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
            <span>Coincidencia</span>
            <select bind:value={formMatch}>
              <option value="any">Calquera das tags</option>
              <option value="all">Todas as tags</option>
            </select>
          </label>
          {#if formError}
            <p class="form-error" role="alert">{formError}</p>
          {/if}
          <div class="form-actions">
            <button class="btn primary" onclick={submitCustom}>
              {editingId ? "Gardar pestana" : "Engadir pestana"}
            </button>
            {#if editingId}
              <button class="btn" onclick={resetForm}>Cancelar edición</button>
            {/if}
          </div>
        </div>
      </section>
    </div>

    <footer class="modal-foot">
      <span class="muted small">Os cambios gárdanse na base de datos local.</span>
      <button class="btn" onclick={onClose} disabled={saving}>Cancelar</button>
      <button class="btn primary" onclick={() => void save()} disabled={saving}>
        {saving ? "Gardando…" : "Gardar"}
      </button>
    </footer>
  </div>
</div>
