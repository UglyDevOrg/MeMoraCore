import type { Locale } from "../preferences/types";

export type MessageKey =
  | "nav.ask"
  | "nav.timeline"
  | "nav.add"
  | "nav.settings"
  | "nav.main"
  | "nav.resize"
  | "title.showPanel"
  | "title.hidePanel"
  | "title.minimize"
  | "title.restore"
  | "title.maximize"
  | "title.close"
  | "settings.title"
  | "settings.close"
  | "settings.appearance"
  | "settings.api"
  | "settings.language"
  | "settings.languageHint"
  | "settings.theme"
  | "settings.themeHint"
  | "settings.theme.laguna"
  | "settings.theme.lagunaDesc"
  | "settings.theme.mono"
  | "settings.theme.monoDesc"
  | "settings.locale.ru"
  | "settings.locale.en"
  | "api.title"
  | "api.providers"
  | "api.active"
  | "api.keySaved"
  | "api.notConfigured"
  | "api.key"
  | "api.keyOptional"
  | "api.keyPlaceholder"
  | "api.keyOptionalPlaceholder"
  | "api.baseUrl"
  | "api.model"
  | "api.save"
  | "api.test"
  | "api.saved"
  | "api.pickProvider"
  | "api.delete"
  | "api.deleted"
  | "ask.search"
  | "ask.chat"
  | "ask.chats"
  | "ask.placeholder"
  | "ask.submit"
  | "ask.model"
  | "ask.mode"
  | "ask.addApi"
  | "ask.thinking"
  | "ask.searching"
  | "ask.deleteChat"
  | "ask.createChatFailed"
  | "ask.newChat"
  | "ask.addChat"
  | "ask.attach"
  | "ask.removeAttach"
  | "ask.dropHint"
  | "ask.attachTooMany"
  | "ask.attachImageTooLarge"
  | "ask.graph"
  | "ask.graphOverview"
  | "ask.graphNetwork"
  | "ask.graphTypes"
  | "ask.graphAll"
  | "timeline.title"
  | "timeline.empty"
  | "timeline.subtitle"
  | "timeline.filters"
  | "timeline.all"
  | "timeline.ideas"
  | "timeline.chats"
  | "timeline.docs"
  | "kind.idea"
  | "kind.chat"
  | "kind.doc"
  | "kind.link"
  | "kind.note"
  | "kind.voice"
  | "kind.photo"
  | "day.today"
  | "day.yesterday";

const ru: Record<MessageKey, string> = {
  "nav.ask": "Спросить",
  "nav.timeline": "Timeline",
  "nav.add": "Добавить",
  "nav.settings": "Настройки",
  "nav.main": "Основная навигация",
  "nav.resize": "Изменить ширину панели",
  "title.showPanel": "Показать панель",
  "title.hidePanel": "Скрыть панель",
  "title.minimize": "Свернуть",
  "title.restore": "Восстановить",
  "title.maximize": "Развернуть",
  "title.close": "Закрыть",
  "settings.title": "Настройки",
  "settings.close": "Закрыть",
  "settings.appearance": "Внешний вид",
  "settings.api": "API",
  "settings.language": "Язык",
  "settings.languageHint": "Интерфейс приложения",
  "settings.theme": "Тема",
  "settings.themeHint": "Палитра интерфейса",
  "settings.theme.laguna": "Laguna",
  "settings.theme.lagunaDesc": "Тёплый тёмный фон и лагунный акцент",
  "settings.theme.mono": "Mono",
  "settings.theme.monoDesc": "Чёрно-белая графика без оттенков",
  "settings.locale.ru": "Русский",
  "settings.locale.en": "English",
  "api.title": "Добавление API нейросетей",
  "api.providers": "Список провайдеров",
  "api.active": "Активен",
  "api.keySaved": "Ключ сохранён",
  "api.notConfigured": "Не настроен",
  "api.key": "API-ключ",
  "api.keyOptional": "API-ключ (необязательно)",
  "api.keyPlaceholder": "Вставь ключ",
  "api.keyOptionalPlaceholder": "Можно оставить пустым",
  "api.baseUrl": "Base URL",
  "api.model": "Модель",
  "api.save": "Сохранить",
  "api.test": "Проверить",
  "api.saved": "Сохранено.",
  "api.pickProvider": "Выбери провайдера слева.",
  "api.delete": "Удалить",
  "api.deleted": "Удалено.",
  "ask.search": "Поиск",
  "ask.chat": "Чат",
  "ask.chats": "Чаты",
  "ask.placeholder": "Напиши что-нибудь…",
  "ask.submit": "Спросить",
  "ask.model": "Нейросеть",
  "ask.mode": "Режим",
  "ask.addApi": "Добавить API",
  "ask.thinking": "Думаю",
  "ask.searching": "Ищу",
  "ask.deleteChat": "Удалить",
  "ask.createChatFailed": "Не удалось создать чат.",
  "ask.newChat": "Новый чат",
  "ask.addChat": "Добавить чат",
  "ask.attach": "Прикрепить",
  "ask.removeAttach": "Убрать вложение",
  "ask.dropHint": "Отпусти файлы сюда",
  "ask.attachTooMany": "Слишком много вложений (максимум 12).",
  "ask.attachImageTooLarge": "Изображение слишком большое (максимум 5 МБ).",
  "ask.graph": "Граф",
  "ask.graphOverview": "Обзор",
  "ask.graphNetwork": "Сеть",
  "ask.graphTypes": "Типы",
  "ask.graphAll": "Все",
  "timeline.title": "Memory Timeline",
  "timeline.empty": "В памяти пока пусто. Добавь первую запись.",
  "timeline.subtitle": "Перемещайся по времени: идеи, проекты, документы и мысли рядом с текущими задачами.",
  "timeline.filters": "Тип записей",
  "timeline.all": "Все",
  "timeline.ideas": "Идеи",
  "timeline.chats": "Переписки",
  "timeline.docs": "Документы",
  "kind.idea": "Идея",
  "kind.chat": "Переписка",
  "kind.doc": "Документ",
  "kind.link": "Ссылка",
  "kind.note": "Заметка",
  "kind.voice": "Голос",
  "kind.photo": "Фото",
  "day.today": "Сегодня",
  "day.yesterday": "Вчера",
};

const en: Record<MessageKey, string> = {
  "nav.ask": "Ask",
  "nav.timeline": "Timeline",
  "nav.add": "Add",
  "nav.settings": "Settings",
  "nav.main": "Main navigation",
  "nav.resize": "Resize side panel",
  "title.showPanel": "Show panel",
  "title.hidePanel": "Hide panel",
  "title.minimize": "Minimize",
  "title.restore": "Restore",
  "title.maximize": "Maximize",
  "title.close": "Close",
  "settings.title": "Settings",
  "settings.close": "Close",
  "settings.appearance": "Appearance",
  "settings.api": "API",
  "settings.language": "Language",
  "settings.languageHint": "App interface language",
  "settings.theme": "Theme",
  "settings.themeHint": "Interface palette",
  "settings.theme.laguna": "Laguna",
  "settings.theme.lagunaDesc": "Warm dark base with a lagoon accent",
  "settings.theme.mono": "Mono",
  "settings.theme.monoDesc": "Black and white, no tint",
  "settings.locale.ru": "Русский",
  "settings.locale.en": "English",
  "api.title": "Add AI provider APIs",
  "api.providers": "Providers",
  "api.active": "Active",
  "api.keySaved": "Key saved",
  "api.notConfigured": "Not configured",
  "api.key": "API key",
  "api.keyOptional": "API key (optional)",
  "api.keyPlaceholder": "Paste your key",
  "api.keyOptionalPlaceholder": "Can be left empty",
  "api.baseUrl": "Base URL",
  "api.model": "Model",
  "api.save": "Save",
  "api.test": "Test",
  "api.saved": "Saved.",
  "api.pickProvider": "Select a provider on the left.",
  "api.delete": "Delete",
  "api.deleted": "Deleted.",
  "ask.search": "Search",
  "ask.chat": "Chat",
  "ask.chats": "Chats",
  "ask.placeholder": "Write something…",
  "ask.submit": "Ask",
  "ask.model": "Model",
  "ask.mode": "Mode",
  "ask.addApi": "Add API",
  "ask.thinking": "Thinking",
  "ask.searching": "Searching",
  "ask.deleteChat": "Delete",
  "ask.createChatFailed": "Could not create chat.",
  "ask.newChat": "New chat",
  "ask.addChat": "Add chat",
  "ask.attach": "Attach",
  "ask.removeAttach": "Remove attachment",
  "ask.dropHint": "Drop files here",
  "ask.attachTooMany": "Too many attachments (max 12).",
  "ask.attachImageTooLarge": "Image is too large (max 5 MB).",
  "ask.graph": "Graph",
  "ask.graphOverview": "Overview",
  "ask.graphNetwork": "Network",
  "ask.graphTypes": "Types",
  "ask.graphAll": "All",
  "timeline.title": "Memory Timeline",
  "timeline.empty": "Memory is empty. Add the first entry.",
  "timeline.subtitle": "Move through time: ideas, projects, documents, and thoughts next to current work.",
  "timeline.filters": "Entry types",
  "timeline.all": "All",
  "timeline.ideas": "Ideas",
  "timeline.chats": "Chats",
  "timeline.docs": "Documents",
  "kind.idea": "Idea",
  "kind.chat": "Chat",
  "kind.doc": "Document",
  "kind.link": "Link",
  "kind.note": "Note",
  "kind.voice": "Voice",
  "kind.photo": "Photo",
  "day.today": "Today",
  "day.yesterday": "Yesterday",
};

const catalogs: Record<Locale, Record<MessageKey, string>> = { ru, en };

export function translate(locale: Locale, key: MessageKey): string {
  return catalogs[locale][key] ?? catalogs.en[key] ?? key;
}
