import { invoke } from "@tauri-apps/api/core";
import type { AskResult, ChatResult, MemoryItem } from "./types";

export function listMemory(kind?: string) {
  return invoke<MemoryItem[]>("list_memory", { kind: kind ?? null });
}

export function askMemory(query: string) {
  return invoke<AskResult>("ask_memory", { query });
}

export function chatMemory(chatId: string, message: string) {
  return invoke<ChatResult>("chat_memory", { chatId, message });
}

export function addMemory(item: {
  kind: string;
  title: string;
  body: string;
  related?: string;
}) {
  return invoke<MemoryItem>("add_memory", { item });
}
