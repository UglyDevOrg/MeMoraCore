import { invoke } from "@tauri-apps/api/core";

export type AuthStyle = "bearer" | "anthropic" | "optional_bearer";
export type ApiStyle = "open_ai_chat" | "anthropic_messages";

export type ProviderMeta = {
  id: string;
  name: string;
  defaultBaseUrl: string;
  authStyle: AuthStyle;
  apiStyle: ApiStyle;
  keyRequired: boolean;
  defaultModel: string;
  docsUrl: string;
};

export type ProviderConfig = {
  providerId: string;
  apiKey: string;
  baseUrl: string;
  model: string;
  enabled: boolean;
};

export type ProviderStatus = {
  meta: ProviderMeta;
  config: ProviderConfig;
  isActive: boolean;
  configured: boolean;
};

export type ActiveProviderInfo = {
  providerId: string | null;
  providerName: string | null;
  model: string | null;
  configured: boolean;
};

export type SaveProviderInput = {
  providerId: string;
  apiKey: string;
  baseUrl: string;
  model: string;
  enabled: boolean;
  setActive: boolean;
};

export type ProviderTestResult = {
  ok: boolean;
  message: string;
};

export function listProviders() {
  return invoke<ProviderStatus[]>("list_providers");
}

export function getActiveProvider() {
  return invoke<ActiveProviderInfo>("get_active_provider");
}

export function saveProvider(input: SaveProviderInput) {
  return invoke<ProviderStatus>("save_provider", { input });
}

export function setActiveProvider(providerId: string) {
  return invoke<void>("set_active_provider", { providerId });
}

export function testProvider(providerId: string) {
  return invoke<ProviderTestResult>("test_provider", { providerId });
}

export function clearProvider(providerId: string) {
  return invoke<void>("clear_provider", { providerId });
}

export function listProviderModels(providerId: string) {
  return invoke<string[]>("list_provider_models", {
    providerId,
    apiKey: null,
    baseUrl: null,
  });
}
