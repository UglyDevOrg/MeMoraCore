import { invoke } from "@tauri-apps/api/core";
import type { AppSettings } from "./types";

export function getSettings() {
  return invoke<AppSettings>("get_settings");
}

export function setModel(model: string) {
  return invoke<AppSettings>("set_model", { model });
}
