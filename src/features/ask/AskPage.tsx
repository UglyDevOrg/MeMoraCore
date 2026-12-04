import { FormEvent, useEffect, useMemo, useRef, useState } from "react";
import { createChat, deleteChat, getChatMessages, listChats } from "../../shared/api/chats";
import { askMemory, chatMemory } from "../../shared/api/memory";
import {
  clearProvider,
  listProviders,
  setActiveProvider,
  type ProviderStatus,
} from "../../shared/api/providers";
import type { AskResult, ChatMessage, ChatSession } from "../../shared/api/types";
import { useT } from "../../shared/i18n/useT";
import { IconDelete } from "../../shared/ui/IconDelete";
import { IconArrowUp, IconChevron, IconPlus } from "../../shared/ui/icons";
import { useSettingsModal } from "../settings/SettingsModalContext";
import { AskMarkdown } from "./AskMarkdown";
import { MockMemoryGraph } from "./MockMemoryGraph";

type Mode = "search" | "chat";
type MenuId = "model" | "mode" | "chats" | null;

const ACTIVE_CHAT_KEY = "mmc.activeChatId";

export function AskPage() {
  const t = useT();
  const { openSettings } = useSettingsModal();
  const [mode, setMode] = useState<Mode>("search");
  const [providers, setProviders] = useState<ProviderStatus[]>([]);
  const [chats, setChats] = useState<ChatSession[]>([]);
  const [activeChatId, setActiveChatId] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<AskResult | null>(null);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [openMenu, setOpenMenu] = useState<MenuId>(null);
  const [leavingChatId, setLeavingChatId] = useState<string | null>(null);
  const toolbarRef = useRef<HTMLDivElement>(null);

  const configured = useMemo(
    () => providers.filter((item) => item.configured),
    [providers],
  );
  const active = useMemo(
    () => providers.find((item) => item.isActive && item.configured) ?? configured[0] ?? null,
    [providers, configured],
  );
  const activeChat = useMemo(
    () => chats.find((item) => item.id === activeChatId) ?? null,
    [chats, activeChatId],
  );
  const modelLabel = active
    ? `${active.meta.name} · ${active.config.model || active.meta.defaultModel}`
    : "API";
  const chatLabel = activeChat?.title ?? t("ask.chats");
  const modeLabel = mode === "search" ? t("ask.search") : t("ask.chat");

  async function reloadProviders() {
    const list = await listProviders();
    setProviders(list);
  }

  async function ensureChats(preferId?: string | null) {
    let list = await listChats();
    if (list.length === 0) {
      const created = await createChat();
      list = [created];
    }
    setChats(list);

    const saved = preferId ?? localStorage.getItem(ACTIVE_CHAT_KEY);
    const nextId =
      (saved && list.some((item) => item.id === saved) ? saved : null) ?? list[0]?.id ?? null;
    setActiveChatId(nextId);
    if (nextId) localStorage.setItem(ACTIVE_CHAT_KEY, nextId);
    return nextId;
  }

  async function loadMessages(chatId: string) {
    const rows = await getChatMessages(chatId);
    setMessages(
      rows
        .filter((item) => item.role === "user" || item.role === "assistant")
        .map((item) => ({
          role: item.role as "user" | "assistant",
          content: item.content,
        })),
    );
  }

  useEffect(() => {
    reloadProviders().catch(() => setProviders([]));
  }, []);

  useEffect(() => {
    function onPointerDown(event: PointerEvent) {
      if (!toolbarRef.current?.contains(event.target as Node)) {
        setOpenMenu(null);
      }
    }
    document.addEventListener("pointerdown", onPointerDown);
    return () => document.removeEventListener("pointerdown", onPointerDown);
  }, []);

  useEffect(() => {
    if (mode !== "chat") return;
    ensureChats()
      .then((id) => {
        if (id) return loadMessages(id);
      })
      .catch((err) => setError(err instanceof Error ? err.message : String(err)));
  }, [mode]);

  useEffect(() => {
    if (mode !== "chat" || !activeChatId) return;
    loadMessages(activeChatId).catch((err) =>
      setError(err instanceof Error ? err.message : String(err)),
    );
  }, [activeChatId]);

  function switchMode(next: Mode) {
    setOpenMenu(null);
    if (next === mode) return;
    setMode(next);
    setQuery("");
    setError(null);
    setResult(null);
    if (next !== "chat") setMessages([]);
  }

  async function onPickProvider(providerId: string) {
    setOpenMenu(null);
    setError(null);
    try {
      await setActiveProvider(providerId);
      await reloadProviders();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function onPickChat(chatId: string) {
    setOpenMenu(null);
    setActiveChatId(chatId);
    localStorage.setItem(ACTIVE_CHAT_KEY, chatId);
    setError(null);
  }

  async function onCreateChat() {
    setOpenMenu(null);
    setError(null);
    try {
      const created = await createChat();
      const list = await listChats();
      setChats(list);
      setActiveChatId(created.id);
      localStorage.setItem(ACTIVE_CHAT_KEY, created.id);
      setMessages([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function onDeleteChat(chatId: string) {
    if (leavingChatId) return;
    setError(null);
    setLeavingChatId(chatId);
    await new Promise((resolve) => window.setTimeout(resolve, 220));
    try {
      await deleteChat(chatId);
      const nextId = await ensureChats(activeChatId === chatId ? null : activeChatId);
      if (nextId) await loadMessages(nextId);
      else setMessages([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLeavingChatId(null);
    }
  }

  async function onDeleteProvider(providerId: string) {
    setError(null);
    try {
      await clearProvider(providerId);
      await reloadProviders();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    const text = query.trim();
    if (!text || loading) return;

    setLoading(true);
    setError(null);
    setOpenMenu(null);

    try {
      if (mode === "search") {
        setResult(await askMemory(text));
        setQuery("");
      } else {
        let chatId = activeChatId;
        if (!chatId) {
          chatId = await ensureChats();
        }
        if (!chatId) throw new Error(t("ask.createChatFailed"));

        setMessages((prev) => [...prev, { role: "user", content: text }]);
        setQuery("");
        try {
          const reply = await chatMemory(chatId, text);
          setMessages((prev) => [...prev, { role: "assistant", content: reply.answer }]);
          const list = await listChats();
          setChats(list);
        } catch (err) {
          setMessages((prev) => (prev.at(-1)?.role === "user" ? prev.slice(0, -1) : prev));
          setQuery(text);
          throw err;
        }
      }
    } catch (err) {
      if (mode === "search") setResult(null);
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  return (
    <section className="ask-page">
      <div className="ask-canvas">
        <MockMemoryGraph dimmed={mode === "chat"} />

        {mode === "search" && loading && (
          <div className="ask-thinking is-search" aria-live="polite" aria-label={t("ask.searching")}>
            <span />
            <span />
            <span />
          </div>
        )}

        {mode === "search" && !loading && result && (
          <div className="ask-result" aria-live="polite">
            <div className="ask-result-body">
              <AskMarkdown content={result.answer} />
              {result.items.length > 0 && (
                <ul>
                  {result.items.map((item) => (
                    <li key={item.id}>
                      <strong>{item.title}</strong>
                      <span>{item.kind}</span>
                    </li>
                  ))}
                </ul>
              )}
            </div>
            <IconDelete
              aria-label={t("title.close")}
              title={t("title.close")}
              onClick={() => setResult(null)}
            />
          </div>
        )}

        {mode === "chat" && (messages.length > 0 || loading) && (
          <div className="ask-chat" aria-live="polite">
            <div className="ask-chat-inner">
              {messages.map((item, index) => (
                <div key={`${item.role}-${index}`} className={`ask-bubble is-${item.role}`}>
                  {item.role === "assistant" ? (
                    <AskMarkdown content={item.content} />
                  ) : (
                    <p>{item.content}</p>
                  )}
                </div>
              ))}
              {loading && (
                <div className="ask-thinking" aria-label={t("ask.thinking")}>
                  <span />
                  <span />
                  <span />
                </div>
              )}
            </div>
          </div>
        )}

        {error && <p className="ask-error">{error}</p>}
      </div>

      <div className="ask-dock">
        <form className="ask-form" onSubmit={onSubmit}>
          <label className="sr-only" htmlFor="ask-q">
            {t("ask.submit")}
          </label>
          <input
            id="ask-q"
            type="text"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("ask.placeholder")}
            autoComplete="off"
          />
          <button
            type="submit"
            className={loading ? "is-busy" : undefined}
            disabled={loading || !query.trim()}
            aria-label={t("ask.submit")}
          >
            <IconArrowUp />
          </button>
        </form>

        <div className="ask-toolbar" ref={toolbarRef}>
          <div className={`ask-pill${openMenu === "model" ? " is-open" : ""}`}>
            <button
              type="button"
              className="ask-pill-btn"
              aria-haspopup="listbox"
              aria-expanded={openMenu === "model"}
              onClick={() => setOpenMenu((cur) => (cur === "model" ? null : "model"))}
            >
              <span className="ask-pill-label">{modelLabel}</span>
              <IconChevron className="ask-pill-chevron" />
            </button>
            {openMenu === "model" && (
              <div className="ask-menu" role="listbox" aria-label={t("ask.model")}>
                <button
                  type="button"
                  className="ask-menu-item ask-menu-add"
                  onClick={() => {
                    setOpenMenu(null);
                    openSettings("api");
                  }}
                >
                  {t("ask.addApi")}
                  <IconPlus className="ask-menu-add-icon" />
                </button>
                {configured.map((item) => {
                  const label = `${item.meta.name} · ${item.config.model || item.meta.defaultModel}`;
                  const selected = active?.meta.id === item.meta.id;
                  return (
                    <div
                      key={item.meta.id}
                      className={`ask-provider-row${selected ? " is-selected" : ""}`}
                    >
                      <button
                        type="button"
                        role="option"
                        aria-selected={selected}
                        className="ask-menu-item"
                        onClick={() => onPickProvider(item.meta.id)}
                      >
                        {label}
                      </button>
                      <IconDelete
                        aria-label={`${t("api.delete")} ${item.meta.name}`}
                        title={t("api.delete")}
                        onClick={() => onDeleteProvider(item.meta.id)}
                      />
                    </div>
                  );
                })}
              </div>
            )}
          </div>

          <div className={`ask-pill${openMenu === "mode" ? " is-open" : ""}`}>
            <button
              type="button"
              className="ask-pill-btn"
              aria-haspopup="listbox"
              aria-expanded={openMenu === "mode"}
              onClick={() => setOpenMenu((cur) => (cur === "mode" ? null : "mode"))}
            >
              <span className="ask-pill-label">{modeLabel}</span>
              <IconChevron className="ask-pill-chevron" />
            </button>
            {openMenu === "mode" && (
              <div className="ask-menu" role="listbox" aria-label={t("ask.mode")}>
                <button
                  type="button"
                  role="option"
                  aria-selected={mode === "search"}
                  className={`ask-menu-item${mode === "search" ? " is-selected" : ""}`}
                  onClick={() => switchMode("search")}
                >
                  {t("ask.search")}
                </button>
                <button
                  type="button"
                  role="option"
                  aria-selected={mode === "chat"}
                  className={`ask-menu-item${mode === "chat" ? " is-selected" : ""}`}
                  onClick={() => switchMode("chat")}
                >
                  {t("ask.chat")}
                </button>
              </div>
            )}
          </div>

          {mode === "chat" && (
            <div className={`ask-pill${openMenu === "chats" ? " is-open" : ""}`}>
              <button
                type="button"
                className="ask-pill-btn"
                aria-haspopup="listbox"
                aria-expanded={openMenu === "chats"}
                onClick={() => setOpenMenu((cur) => (cur === "chats" ? null : "chats"))}
              >
                <span className="ask-pill-label">{chatLabel}</span>
                <IconChevron className="ask-pill-chevron" />
              </button>
              {openMenu === "chats" && (
                <div className="ask-menu ask-menu-chats" role="listbox" aria-label={t("ask.chats")}>
                  <button type="button" className="ask-menu-item ask-menu-add" onClick={onCreateChat}>
                    {t("ask.addChat")}
                    <IconPlus className="ask-menu-add-icon" />
                  </button>
                  {chats.map((item) => (
                    <div
                      key={item.id}
                      className={`ask-chat-row${item.id === activeChatId ? " is-selected" : ""}${
                        item.id === leavingChatId ? " is-leaving" : ""
                      }`}
                    >
                      <button
                        type="button"
                        role="option"
                        aria-selected={item.id === activeChatId}
                        className="ask-menu-item"
                        onClick={() => onPickChat(item.id)}
                      >
                        {item.title}
                      </button>
                      <IconDelete
                        aria-label={`${t("ask.deleteChat")} ${item.title}`}
                        title={t("ask.deleteChat")}
                        disabled={leavingChatId === item.id}
                        onClick={() => onDeleteChat(item.id)}
                      />
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
