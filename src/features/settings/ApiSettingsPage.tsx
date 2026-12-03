import { FormEvent, useEffect, useMemo, useState } from "react";
import {
  listProviders,
  saveProvider,
  testProvider,
  type ProviderStatus,
} from "../../shared/api/providers";

export function ApiSettingsPage() {
  const [providers, setProviders] = useState<ProviderStatus[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [apiKey, setApiKey] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [model, setModel] = useState("");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const selected = useMemo(
    () => providers.find((item) => item.meta.id === selectedId) ?? null,
    [providers, selectedId],
  );

  async function reload(preferId?: string) {
    const list = await listProviders();
    setProviders(list);
    const nextId =
      preferId ??
      list.find((item) => item.isActive)?.meta.id ??
      list[0]?.meta.id ??
      null;
    setSelectedId(nextId);
  }

  useEffect(() => {
    reload().catch((err) => setError(err instanceof Error ? err.message : String(err)));
  }, []);

  useEffect(() => {
    if (!selected) return;
    setApiKey(selected.config.apiKey);
    setBaseUrl(selected.config.baseUrl || selected.meta.defaultBaseUrl);
    setModel(selected.config.model || selected.meta.defaultModel);
    setMessage(null);
    setError(null);
  }, [selected?.meta.id]);

  async function onSave(event: FormEvent) {
    event.preventDefault();
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      await saveProvider({
        providerId: selected.meta.id,
        apiKey,
        baseUrl,
        model,
        enabled: true,
        setActive: false,
      });
      await reload(selected.meta.id);
      setMessage("Сохранено.");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function onTest() {
    if (!selected) return;
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await saveProvider({
        providerId: selected.meta.id,
        apiKey,
        baseUrl,
        model,
        enabled: true,
        setActive: false,
      });
      const result = await testProvider(selected.meta.id);
      if (result.ok) setMessage(result.message);
      else setError(result.message);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="api-page">
      <header className="api-top">
        <h1>Добавление API Нейросетей</h1>
      </header>

      <div className="api-layout">
        <aside className="api-list" aria-label="Список провайдеров">
          {providers.map((item) => (
            <button
              key={item.meta.id}
              type="button"
              className={`api-list-item${selectedId === item.meta.id ? " is-selected" : ""}`}
              onClick={() => setSelectedId(item.meta.id)}
            >
              <strong>{item.meta.name}</strong>
              <span>
                {item.isActive ? "Активен" : item.configured ? "Ключ сохранён" : "Не настроен"}
              </span>
            </button>
          ))}
        </aside>

        <div className="api-detail">
          {selected ? (
            <form className="api-form" onSubmit={onSave}>
              <div className="api-field">
                <label htmlFor="api-key">
                  {selected.meta.keyRequired ? "API-ключ" : "API-ключ (необязательно)"}
                </label>
                <input
                  id="api-key"
                  type="password"
                  value={apiKey}
                  onChange={(event) => setApiKey(event.target.value)}
                  placeholder={selected.meta.keyRequired ? "Вставь ключ" : "Можно оставить пустым"}
                  autoComplete="off"
                />
              </div>

              <div className="api-field">
                <label htmlFor="api-base">Base URL</label>
                <input
                  id="api-base"
                  type="url"
                  value={baseUrl}
                  onChange={(event) => setBaseUrl(event.target.value)}
                  placeholder={selected.meta.defaultBaseUrl}
                  autoComplete="off"
                />
              </div>

              <div className="api-field">
                <label htmlFor="api-model">Модель</label>
                <input
                  id="api-model"
                  type="text"
                  value={model}
                  onChange={(event) => setModel(event.target.value)}
                  placeholder={selected.meta.defaultModel}
                  autoComplete="off"
                />
              </div>

              <div className="api-actions">
                <button type="submit" disabled={busy || !model.trim()}>
                  Сохранить
                </button>
                <button type="button" disabled={busy || !model.trim()} onClick={onTest}>
                  Проверить
                </button>
              </div>

              {message && <p className="api-ok">{message}</p>}
              {error && <p className="api-error">{error}</p>}
            </form>
          ) : (
            <p className="empty">Выбери провайдера слева.</p>
          )}
        </div>
      </div>
    </section>
  );
}
