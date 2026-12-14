import type { Project } from "./types";

export function resolveDefaultAction(
  project: Project | null,
  globalDefaultSlug: string | null,
): string | null {
  if (!project) return null;

  const available = project.actions.filter((action) => action.visible && action.available);

  if (
    project.defaultActionSlug &&
    available.some((action) => action.slug === project.defaultActionSlug)
  ) {
    return project.defaultActionSlug;
  }

  if (
    globalDefaultSlug &&
    available.some((action) => action.slug === globalDefaultSlug)
  ) {
    return globalDefaultSlug;
  }

  return available[0]?.slug ?? null;
}
