import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { applyPreferences, loadPreferences, savePreferences } from "./storage";
import type { Locale, Preferences, ThemeId } from "./types";

type PreferencesContextValue = Preferences & {
  setLocale: (locale: Locale) => void;
  setTheme: (theme: ThemeId) => void;
};

const PreferencesContext = createContext<PreferencesContextValue | null>(null);

const initial = loadPreferences();
applyPreferences(initial);

export function PreferencesProvider({ children }: { children: ReactNode }) {
  const [prefs, setPrefs] = useState<Preferences>(initial);

  const setLocale = useCallback((locale: Locale) => {
    setPrefs((prev) => {
      const next = { ...prev, locale };
      savePreferences(next);
      applyPreferences(next);
      return next;
    });
  }, []);

  const setTheme = useCallback((theme: ThemeId) => {
    setPrefs((prev) => {
      const next = { ...prev, theme };
      savePreferences(next);
      applyPreferences(next);
      return next;
    });
  }, []);

  const value = useMemo(
    () => ({
      ...prefs,
      setLocale,
      setTheme,
    }),
    [prefs, setLocale, setTheme],
  );

  return <PreferencesContext.Provider value={value}>{children}</PreferencesContext.Provider>;
}

export function usePreferences() {
  const ctx = useContext(PreferencesContext);
  if (!ctx) throw new Error("PreferencesProvider missing");
  return ctx;
}
