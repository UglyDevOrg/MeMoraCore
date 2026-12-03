import { useEffect, useMemo, useState } from "react";
import { listMemory } from "../../shared/api/memory";
import type { MemoryItem } from "../../shared/api/types";
import { KIND_LABEL, relativeDay, timeOfDay } from "./format";

const FILTERS = [
  { id: "all", label: "Все" },
  { id: "idea", label: "Идеи" },
  { id: "chat", label: "Переписки" },
  { id: "doc", label: "Документы" },
] as const;

export function TimelinePage() {
  const [filter, setFilter] = useState("all");
  const [items, setItems] = useState<MemoryItem[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listMemory(filter === "all" ? undefined : filter)
      .then(setItems)
      .catch((err) => setError(err instanceof Error ? err.message : String(err)));
  }, [filter]);

  const groups = useMemo(() => {
    const map = new Map<string, MemoryItem[]>();
    for (const item of items) {
      const key = relativeDay(item.createdAt);
      const list = map.get(key) ?? [];
      list.push(item);
      map.set(key, list);
    }
    return Array.from(map.entries());
  }, [items]);

  return (
    <section className="timeline-page">
      <header className="timeline-top">
        <div>
          <h1>Memory Timeline</h1>
          <p>Перемещайся по времени: идеи, проекты, документы и мысли рядом с текущими задачами.</p>
        </div>
        <div className="filters" role="group" aria-label="Тип записей">
          {FILTERS.map((item) => (
            <button
              key={item.id}
              type="button"
              aria-pressed={filter === item.id}
              onClick={() => setFilter(item.id)}
            >
              {item.label}
            </button>
          ))}
        </div>
      </header>

      {error && <p className="ask-error">{error}</p>}

      <div className="timeline-feed">
        {groups.map(([day, dayItems]) => (
          <div className="day" key={day}>
            <div className="day-label">{day}</div>
            <div className="day-list">
              {dayItems.map((item) => (
                <article className="tl-item" data-kind={item.kind} key={item.id}>
                  <div className="tl-item-top">
                    <strong>{item.title}</strong>
                    <time dateTime={item.createdAt}>{timeOfDay(item.createdAt)}</time>
                  </div>
                  <div className="kind">{KIND_LABEL[item.kind] ?? item.kind}</div>
                  {item.body && <p>{item.body}</p>}
                  {item.related && <div className="related">{item.related}</div>}
                </article>
              ))}
            </div>
          </div>
        ))}
        {!error && groups.length === 0 && (
          <p className="empty">В памяти пока пусто. Добавь первую запись.</p>
        )}
      </div>
    </section>
  );
}
