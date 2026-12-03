import { invoke } from "@tauri-apps/api/core";
import type { ChatSession, StoredChatMessage } from "./types";

export function listChats() {
  return invoke<ChatSession[]>("list_chats");
}

export function createChat() {
  return invoke<ChatSession>("create_chat");
}

export function deleteChat(chatId: string) {
  return invoke<void>("delete_chat", { chatId });
}

export function getChatMessages(chatId: string) {
  return invoke<StoredChatMessage[]>("get_chat_messages", { chatId });
}
