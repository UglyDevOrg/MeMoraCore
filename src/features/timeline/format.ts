export const KIND_LABEL: Record<string, string> = {
  idea: "Идея",
  chat: "Переписка",
  doc: "Документ",
  link: "Ссылка",
  note: "Заметка",
  voice: "Голос",
};

export function relativeDay(iso: string) {
  const date = new Date(iso);
  const now = new Date();
  const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const startThat = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const diffDays = Math.round((startToday.getTime() - startThat.getTime()) / 86400000);
  if (diffDays <= 0) return "Сегодня";
  if (diffDays === 1) return "Вчера";
  if (diffDays < 7) return `${diffDays} дня назад`;
  if (diffDays < 14) return "1 неделя назад";
  return `${Math.round(diffDays / 7)} недели назад`;
}

export function timeOfDay(iso: string) {
  return new Date(iso).toLocaleTimeString("ru-RU", {
    hour: "2-digit",
    minute: "2-digit",
  });
}
