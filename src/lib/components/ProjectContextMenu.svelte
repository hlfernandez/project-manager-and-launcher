<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Project } from "../types";
  import { resolveDefaultAction } from "../actions";
  import { t } from "../i18n/index.svelte";

  interface Props {
    project: Project;
    x: number;
    y: number;
    defaultActionSlug: string | null;
    onOpenDefault: () => void;
    onCopyPath: () => void;
    onConfigureActions: () => void;
    onConfigureUrls: () => void;
    onArchive: () => void;
    onDelete: () => void;
    onClose: () => void;
  }

  let {
    project,
    x,
    y,
    defaultActionSlug,
    onOpenDefault,
    onCopyPath,
    onConfigureActions,
    onConfigureUrls,
    onArchive,
    onDelete,
    onClose,
  }: Props = $props();

  let menuEl: HTMLDivElement | undefined = $state();
  let posX = $state(untrack(() => x));
  let posY = $state(untrack(() => y));

  const defaultSlug = $derived(resolveDefaultAction(project, defaultActionSlug));
  const defaultAction = $derived(
    defaultSlug
      ? (project.actions.find((action) => action.slug === defaultSlug) ?? null)
      : null,
  );

  function run(action: () => void): void {
    action();
    onClose();
  }

  function enabledItems(): HTMLButtonElement[] {
    if (!menuEl) return [];
    return Array.from(
      menuEl.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)'),
    );
  }

  function focusItem(index: number): void {
    const items = enabledItems();
    if (items.length === 0) return;
    const bounded = (index + items.length) % items.length;
    items[bounded].focus();
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (!menuEl) return;
    const items = enabledItems();
    const current = items.indexOf(document.activeElement as HTMLButtonElement);

    switch (event.key) {
      case "Escape":
        event.preventDefault();
        onClose();
        break;
      case "ArrowDown":
        event.preventDefault();
        focusItem(current < 0 ? 0 : current + 1);
        break;
      case "ArrowUp":
        event.preventDefault();
        focusItem(current <= 0 ? items.length - 1 : current - 1);
        break;
      case "Home":
        event.preventDefault();
        focusItem(0);
        break;
      case "End":
        event.preventDefault();
        focusItem(items.length - 1);
        break;
      case "Tab":
        event.preventDefault();
        onClose();
        break;
    }
  }

  onMount(() => {
    const handlePointerDown = (event: PointerEvent): void => {
      if (menuEl && event.target instanceof Node && !menuEl.contains(event.target)) {
        onClose();
      }
    };
    const close = (): void => onClose();

    window.addEventListener("pointerdown", handlePointerDown, true);
    window.addEventListener("blur", close);
    window.addEventListener("resize", close);
    window.addEventListener("scroll", close, true);

    return () => {
      window.removeEventListener("pointerdown", handlePointerDown, true);
      window.removeEventListener("blur", close);
      window.removeEventListener("resize", close);
      window.removeEventListener("scroll", close, true);
    };
  });

  $effect(() => {
    if (!menuEl) return;
    const rect = menuEl.getBoundingClientRect();
    const maxX = Math.max(8, window.innerWidth - rect.width - 8);
    const maxY = Math.max(8, window.innerHeight - rect.height - 8);
    posX = Math.min(x, maxX);
    posY = Math.min(y, maxY);
    const first = menuEl.querySelector<HTMLButtonElement>(
      '[role="menuitem"]:not(:disabled)',
    );
    first?.focus();
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="context-menu"
  role="menu"
  tabindex="-1"
  bind:this={menuEl}
  style={`left: ${posX}px; top: ${posY}px;`}
  oncontextmenu={(event) => event.preventDefault()}
>
  <button
    class="context-menu-item"
    role="menuitem"
    disabled={!defaultAction}
    title={!defaultAction ? t("contextMenu.noDefaultAction") : undefined}
    onclick={() => run(onOpenDefault)}
  >
    <span>{t("contextMenu.open")}</span>
    {#if defaultAction}
      <span class="context-menu-hint">
        {defaultAction.label}{#if defaultAction.shortcut} · {defaultAction.shortcut}{/if}
      </span>
    {/if}
  </button>

  <div class="context-menu-separator" role="separator"></div>

  <button class="context-menu-item" role="menuitem" onclick={() => run(onCopyPath)}>
    {t("contextMenu.copyPath")}
  </button>
  <button
    class="context-menu-item"
    role="menuitem"
    onclick={() => run(onConfigureActions)}
  >
    {t("contextMenu.configureActions")}
  </button>
  <button class="context-menu-item" role="menuitem" onclick={() => run(onConfigureUrls)}>
    {t("contextMenu.configureUrls")}
  </button>

  <div class="context-menu-separator" role="separator"></div>

  <button class="context-menu-item" role="menuitem" onclick={() => run(onArchive)}>
    {project.archived ? t("detail.unarchive") : t("detail.archive")}
  </button>

  <div class="context-menu-separator" role="separator"></div>

  <button
    class="context-menu-item danger"
    role="menuitem"
    onclick={() => run(onDelete)}
  >
    {t("contextMenu.deleteMetadata")}
  </button>
</div>
