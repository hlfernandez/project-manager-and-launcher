export type ThemePreference = "system" | "light" | "dark";

const STORAGE_KEY = "ui.theme";

const DARK_QUERY = "(prefers-color-scheme: dark)";

let preference = $state<ThemePreference>("system");
let mediaQuery: MediaQueryList | null = null;

export function parseThemePreference(value: string | null | undefined): ThemePreference {
  return value === "light" || value === "dark" || value === "system" ? value : "system";
}

function readStoredTheme(): ThemePreference {
  try {
    return parseThemePreference(localStorage.getItem(STORAGE_KEY));
  } catch {
    return "system";
  }
}

function storeTheme(value: ThemePreference): void {
  try {
    localStorage.setItem(STORAGE_KEY, value);
  } catch {
    // A caché é opcional; a fonte de verdade é a base de datos.
  }
}

function systemPrefersDark(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia(DARK_QUERY).matches
  );
}

function syncResolvedTheme(): void {
  const dark = preference === "dark" || (preference === "system" && systemPrefersDark());
  if (typeof document !== "undefined") {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  }
}

function handleSystemChange(): void {
  if (preference === "system") {
    syncResolvedTheme();
  }
}

function setSystemListener(enabled: boolean): void {
  if (typeof window === "undefined") return;

  if (mediaQuery) {
    mediaQuery.removeEventListener("change", handleSystemChange);
    mediaQuery = null;
  }

  if (enabled && typeof window.matchMedia === "function") {
    mediaQuery = window.matchMedia(DARK_QUERY);
    mediaQuery.addEventListener("change", handleSystemChange);
  }
}

export function applyTheme(value: ThemePreference): void {
  preference = value;
  storeTheme(value);
  setSystemListener(value === "system");
  syncResolvedTheme();
}

export function currentThemePreference(): ThemePreference {
  return preference;
}

export function initializeTheme(): void {
  applyTheme(readStoredTheme());
}
