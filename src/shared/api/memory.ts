import { invoke } from "@tauri-apps/api/core";
import type { AskResult, ChatAttachment, ChatResult, MemoryItem } from "./types";

export function listMemory(kind?: string) {
  return invoke<MemoryItem[]>("list_memory", { kind: kind ?? null });
}

export function askMemory(query: string) {
  return invoke<AskResult>("ask_memory", { query });
}

export function chatMemory(
  chatId: string,
  message: string,
  attachments?: ChatAttachment[],
) {
  return invoke<ChatResult>("chat_memory", {
    chatId,
    message,
    attachments: attachments ?? null,
  });
}

export function prepareChatAttachments(paths: string[], limit?: number) {
  return invoke<ChatAttachment[]>("prepare_chat_attachments", {
    paths,
    limit: limit ?? null,
  });
}

export function addMemory(item: {
  kind: string;
  title: string;
  body: string;
  related?: string;
}) {
  return invoke<MemoryItem>("add_memory", { item });
}
