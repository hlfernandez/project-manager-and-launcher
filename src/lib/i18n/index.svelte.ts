import { en } from "./en";
import { gl, type MessageKey } from "./gl";

export type Locale = "gl" | "en";
export type LocalePreference = Locale | "system";
export type PluralKey =
  | "list.changes"
  | "status.projects"
  | "status.folders"
  | "detail.opened"
  | "toast.scanErrors"
  | "time.minutes"
  | "time.hours"
  | "time.days"
  | "time.months"
  | "time.years";

const dictionaries: Record<Locale, Record<MessageKey, string>> = { gl, en };
const pluralRules = new Map<Locale, Intl.PluralRules>();

let locale = $state<Locale>("gl");
let preference = $state<LocalePreference>("gl");

function rulesFor(value: Locale): Intl.PluralRules {
  let rules = pluralRules.get(value);
  if (!rules) {
    rules = new Intl.PluralRules(value);
    pluralRules.set(value, rules);
  }
  return rules;
}

function interpolate(template: string, params: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = params[name];
    return value === undefined ? match : String(value);
  });
}

export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
  const dictionary = dictionaries[locale];
  const template = dictionary[key] ?? dictionaries.gl[key] ?? key;
  return interpolate(template, params);
}

export function tp(
  base: PluralKey,
  count: number,
  params: Record<string, string | number> = {},
): string {
  const rule = rulesFor(locale).select(count);
  const key = `${base}.${rule}` as MessageKey;
  const fallback = `${base}.other` as MessageKey;
  const dictionary = dictionaries[locale];
  const template = dictionary[key] ?? dictionary[fallback] ?? dictionaries.gl[fallback];
  return interpolate(template, { count, ...params });
}

export function currentLocale(): Locale {
  return locale;
}

export function currentLocalePreference(): LocalePreference {
  return preference;
}

export function resolveLocale(value: LocalePreference): Locale {
  if (value !== "system") return value;

  const candidates =
    typeof navigator !== "undefined"
      ? navigator.languages?.length
        ? navigator.languages
        : [navigator.language]
      : [];

  for (const candidate of candidates) {
    const language = candidate.toLocaleLowerCase();
    if (language.startsWith("gl")) return "gl";
    if (language.startsWith("en")) return "en";
  }
  return "gl";
}

export function applyLocale(value: LocalePreference): void {
  preference = value;
  locale = resolveLocale(value);
  if (typeof document !== "undefined") {
    document.documentElement.lang = locale;
  }
}

export function parseLocalePreference(value: string | null | undefined): LocalePreference {
  return value === "gl" || value === "en" || value === "system" ? value : "gl";
}
