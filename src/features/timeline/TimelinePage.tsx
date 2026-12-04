import { useEffect, useMemo, useState } from "react";
import { listMemory } from "../../shared/api/memory";
import type { MemoryItem } from "../../shared/api/types";
import { useT } from "../../shared/i18n/useT";
import { usePreferences } from "../../shared/preferences/PreferencesProvider";
import { KIND_KEYS, relativeDay, timeOfDay } from "./format";

export function TimelinePage() {
  const t = useT();
  const { locale } = usePreferences();
  const [filter, setFilter] = useState("all");
  const [items, setItems] = useState<MemoryItem[]>([]);
  const [error, setError] = useState<string | null>(null);

  const filters = useMemo(
    () =>
      [
        { id: "all", label: t("timeline.all") },
        { id: "idea", label: t("timeline.ideas") },
        { id: "chat", label: t("timeline.chats") },
        { id: "doc", label: t("timeline.docs") },
      ] as const,
    [t],
  );

  useEffect(() => {
    listMemory(filter === "all" ? undefined : filter)
      .then(setItems)
      .catch((err) => setError(err instanceof Error ? err.message : String(err)));
  }, [filter]);

  const groups = useMemo(() => {
    const map = new Map<string, MemoryItem[]>();
    for (const item of items) {
      const key = relativeDay(item.createdAt, locale, t);
      const list = map.get(key) ?? [];
      list.push(item);
      map.set(key, list);
    }
    return Array.from(map.entries());
  }, [items, locale, t]);

  return (
    <section className="timeline-page">
      <header className="timeline-top">
        <div>
          <h1>{t("timeline.title")}</h1>
          <p>{t("timeline.subtitle")}</p>
        </div>
        <div className="filters" role="group" aria-label={t("timeline.filters")}>
          {filters.map((item) => (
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
                    <time dateTime={item.createdAt}>{timeOfDay(item.createdAt, locale)}</time>
                  </div>
                  <div className="kind">{KIND_KEYS[item.kind] ? t(KIND_KEYS[item.kind]) : item.kind}</div>
                  {item.body && <p>{item.body}</p>}
                  {item.related && <div className="related">{item.related}</div>}
                </article>
              ))}
            </div>
          </div>
        ))}
        {!error && groups.length === 0 && <p className="empty">{t("timeline.empty")}</p>}
      </div>
    </section>
  );
}
