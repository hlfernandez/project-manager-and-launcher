export function normalize(value: string): string {
  return value
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLocaleLowerCase();
}

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) {
    return String((error as { message: unknown }).message);
  }
  return String(error);
}

export function formatRelative(iso: string | null): string {
  if (!iso) return "nunca";
  const then = new Date(iso).getTime();
  if (!Number.isFinite(then)) return "nunca";

  const minutes = Math.floor((Date.now() - then) / 60_000);
  if (minutes < 1) return "agora mesmo";
  if (minutes < 60) return `hai ${minutes} min`;

  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `hai ${hours} h`;

  const days = Math.floor(hours / 24);
  if (days < 30) return `hai ${days} d`;

  const months = Math.floor(days / 30);
  if (months < 12) return `hai ${months} meses`;

  return `hai ${Math.floor(months / 12)} anos`;
}

export function isRecent(iso: string | null, days = 14): boolean {
  if (!iso) return false;
  const then = new Date(iso).getTime();
  return Number.isFinite(then) && Date.now() - then < days * 86_400_000;
}

export function parseTags(value: string): string[] {
  const seen = new Set<string>();
  const tags: string[] = [];
  for (const raw of value.split(",")) {
    const tag = raw.trim();
    const key = tag.toLocaleLowerCase();
    if (tag && !seen.has(key)) {
      seen.add(key);
      tags.push(tag);
    }
  }
  return tags;
}
