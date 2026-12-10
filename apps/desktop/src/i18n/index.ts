import { EN_DICT } from "./en.ts";
import { ZH_TW_DICT } from "./zhTW.ts";

export type Locale = "zh-CN" | "zh-TW" | "en";

export const LOCALE_STORAGE_KEY = "nekodrop.locale";

export const LOCALE_OPTIONS: ReadonlyArray<{
  id: Locale;
  label: string;
  shortLabel: string;
}> = [
  { id: "zh-CN", label: "简体中文", shortLabel: "简" },
  { id: "zh-TW", label: "繁體中文", shortLabel: "繁" },
  { id: "en", label: "English", shortLabel: "EN" }
];

export function normalizeLocale(raw: string | null | undefined): Locale | null {
  if (!raw) return null;
  if (raw === "zh-CN" || raw === "zh-TW" || raw === "en") return raw;
  const lower = raw.toLowerCase();
  if (lower.startsWith("zh-tw") || lower.startsWith("zh-hk") || lower.startsWith("zh-mo") || lower.includes("hant")) {
    return "zh-TW";
  }
  if (lower.startsWith("en")) return "en";
  if (lower.startsWith("zh")) return "zh-CN";
  return null;
}

export function readInitialLocale(): Locale {
  if (typeof window === "undefined") return "zh-CN";
  try {
    const saved = normalizeLocale(window.localStorage.getItem(LOCALE_STORAGE_KEY));
    if (saved) return saved;
  } catch {
    // Storage can be unavailable even when browser language preferences are readable.
  }
  for (const preference of window.navigator?.languages ?? []) {
    const locale = normalizeLocale(preference);
    if (locale) return locale;
  }
  return normalizeLocale(window.navigator?.language) ?? "zh-CN";
}

export function writeLocale(locale: Locale) {
  if (typeof document !== "undefined") {
    document.documentElement.lang = locale;
  }
  try {
    if (typeof window !== "undefined") {
      window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
    }
  } catch {
    /* ignore storage failures */
  }
}

function interpolate(template: string, vars?: Record<string, string | number>): string {
  if (!vars) return template;
  return template.replace(/\{(\w+)\}/g, (_, key: string) =>
    key in vars ? String(vars[key]) : `{${key}}`
  );
}

export function translate(
  locale: Locale,
  text: string,
  vars?: Record<string, string | number>
): string {
  const mapped =
    locale === "zh-TW"
      ? (ZH_TW_DICT[text] ?? text)
      : locale === "en"
        ? (EN_DICT[text] ?? text)
        : text;
  return interpolate(mapped, vars);
}
