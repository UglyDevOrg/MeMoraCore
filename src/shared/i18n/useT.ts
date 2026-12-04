import { useCallback } from "react";
import { usePreferences } from "../preferences/PreferencesProvider";
import { translate, type MessageKey } from "./messages";

export function useT() {
  const { locale } = usePreferences();
  return useCallback((key: MessageKey) => translate(locale, key), [locale]);
}
