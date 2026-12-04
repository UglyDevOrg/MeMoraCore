import type { Locale, Preferences, ThemeId } from "./types";

const KEY = "mmc.preferences";

const DEFAULTS: Preferences = {
  locale: "ru",
  theme: "mono",
};

function isLocale(value: unknown): value is Locale {
  return value === "ru" || value === "en";
}

function isTheme(value: unknown): value is ThemeId {
  return value === "laguna" || value === "mono";
}

export function loadPreferences(): Preferences {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return { ...DEFAULTS };
    const parsed = JSON.parse(raw) as Partial<Preferences>;
    return {
      locale: isLocale(parsed.locale) ? parsed.locale : DEFAULTS.locale,
      theme: isTheme(parsed.theme) ? parsed.theme : DEFAULTS.theme,
    };
  } catch {
    return { ...DEFAULTS };
  }
}

export function savePreferences(prefs: Preferences) {
  localStorage.setItem(KEY, JSON.stringify(prefs));
}

export function applyPreferences(prefs: Preferences) {
  document.documentElement.setAttribute("data-theme", prefs.theme);
  document.documentElement.lang = prefs.locale;
}
