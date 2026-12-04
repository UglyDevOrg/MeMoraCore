import type { ChatAttachment } from "../../shared/api/types";

export type PendingAttachment = {
  id: string;
  kind: "image" | "file" | "folder";
  name: string;
  mime: string;
  data: string;
  previewUrl?: string;
};

const MAX_ATTACHMENTS = 12;
const MAX_IMAGE_BYTES = 5 * 1024 * 1024;
const MAX_FILE_CHARS = 200_000;
const MAX_FOLDER_FILES = 40;
const MAX_FOLDER_CHARS = 200_000;
const IMAGE_TYPES = new Set(["image/png", "image/jpeg", "image/jpg", "image/gif", "image/webp"]);

function uid() {
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 9)}`;
}

function looksBinary(bytes: Uint8Array) {
  const n = Math.min(bytes.length, 8192);
  for (let i = 0; i < n; i += 1) {
    if (bytes[i] === 0) return true;
  }
  return false;
}

function bytesToBase64(bytes: Uint8Array) {
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function normalizeImageMime(mime: string, name: string) {
  const lower = mime.toLowerCase();
  if (IMAGE_TYPES.has(lower)) {
    return lower === "image/jpg" ? "image/jpeg" : lower;
  }
  const ext = name.split(".").pop()?.toLowerCase();
  if (ext === "png") return "image/png";
  if (ext === "jpg" || ext === "jpeg") return "image/jpeg";
  if (ext === "gif") return "image/gif";
  if (ext === "webp") return "image/webp";
  return "image/png";
}

function isImageFile(file: File) {
  if (IMAGE_TYPES.has(file.type.toLowerCase())) return true;
  return /\.(png|jpe?g|gif|webp)$/i.test(file.name);
}

async function fileToPending(file: File, pathName?: string): Promise<PendingAttachment> {
  const name = pathName?.trim() || file.name || "file";
  if (isImageFile(file)) {
    if (file.size > MAX_IMAGE_BYTES) {
      throw new Error(`IMAGE_TOO_LARGE:${name}`);
    }
    const buffer = new Uint8Array(await file.arrayBuffer());
    const mime = normalizeImageMime(file.type, name);
    return {
      id: uid(),
      kind: "image",
      name,
      mime,
      data: bytesToBase64(buffer),
      previewUrl: URL.createObjectURL(file),
    };
  }

  const buffer = new Uint8Array(await file.arrayBuffer());
  if (looksBinary(buffer)) {
    return {
      id: uid(),
      kind: "file",
      name,
      mime: file.type || "application/octet-stream",
      data: `(binary file, ${file.size} bytes — содержимое не прочитано)`,
    };
  }

  let text = new TextDecoder("utf-8", { fatal: false }).decode(buffer);
  if (text.length > MAX_FILE_CHARS) {
    text = `${text.slice(0, MAX_FILE_CHARS)}\n…`;
  }
  return {
    id: uid(),
    kind: "file",
    name,
    mime: file.type || "text/plain",
    data: text,
  };
}

async function folderFileSnippet(file: File, rel: string): Promise<string> {
  if (isImageFile(file)) return `[image: ${rel}]`;
  const buffer = new Uint8Array(await file.arrayBuffer());
  if (looksBinary(buffer)) {
    return `[file: ${rel}]\n(binary file, ${file.size} bytes)`;
  }
  let text = new TextDecoder("utf-8", { fatal: false }).decode(buffer);
  if (text.length > 8000) text = `${text.slice(0, 8000)}\n…`;
  return `[file: ${rel}]\n${text}`;
}

async function readDirectoryAsFolder(
  entry: FileSystemDirectoryEntry,
): Promise<PendingAttachment> {
  const parts: string[] = [];
  let included = 0;
  let totalChars = 0;
  let truncated = false;

  async function walk(dir: FileSystemDirectoryEntry, prefix: string) {
    if (included >= MAX_FOLDER_FILES || totalChars >= MAX_FOLDER_CHARS) {
      truncated = true;
      return;
    }
    const reader = dir.createReader();
    const children: FileSystemEntry[] = [];
    for (;;) {
      const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => {
        reader.readEntries(resolve, reject);
      });
      if (batch.length === 0) break;
      children.push(...batch);
    }

    for (const child of children) {
      if (included >= MAX_FOLDER_FILES || totalChars >= MAX_FOLDER_CHARS) {
        truncated = true;
        break;
      }
      if (child.isFile) {
        const fileEntry = child as FileSystemFileEntry;
        const file = await new Promise<File>((resolve, reject) => {
          fileEntry.file(resolve, reject);
        });
        const rel = prefix ? `${prefix}/${file.name}` : file.name;
        const snippet = await folderFileSnippet(file, rel);
        parts.push(snippet);
        totalChars += snippet.length;
        included += 1;
      } else if (child.isDirectory) {
        const next = prefix ? `${prefix}/${child.name}` : child.name;
        await walk(child as FileSystemDirectoryEntry, next);
      }
    }
  }

  await walk(entry, "");
  let data =
    parts.length === 0 ? "(папка пуста или файлы не прочитаны)" : parts.join("\n\n");
  if (truncated) {
    data += `\n\n… (показаны первые ${included} файлов, остальное пропущено)`;
  }

  return {
    id: uid(),
    kind: "folder",
    name: entry.name || "folder",
    mime: "inode/directory",
    data,
  };
}

async function readEntry(entry: FileSystemEntry): Promise<PendingAttachment[]> {
  if (entry.isDirectory) {
    return [await readDirectoryAsFolder(entry as FileSystemDirectoryEntry)];
  }
  if (!entry.isFile) return [];
  const fileEntry = entry as FileSystemFileEntry;
  const file = await new Promise<File>((resolve, reject) => {
    fileEntry.file(resolve, reject);
  });
  return [await fileToPending(file)];
}

export function revokeAttachment(item: PendingAttachment) {
  if (item.previewUrl?.startsWith("blob:")) URL.revokeObjectURL(item.previewUrl);
}

export function pendingFromChat(items: ChatAttachment[]): PendingAttachment[] {
  return items.map((item) => ({
    id: uid(),
    kind: item.kind,
    name: item.name,
    mime: item.mime,
    data: item.data,
    previewUrl:
      item.kind === "image" ? `data:${item.mime};base64,${item.data}` : undefined,
  }));
}

export function revokeAll(items: PendingAttachment[]) {
  for (const item of items) revokeAttachment(item);
}

export function toChatAttachments(items: PendingAttachment[]): ChatAttachment[] {
  return items.map((item) => ({
    kind: item.kind,
    name: item.name,
    mime: item.mime,
    data: item.data,
  }));
}

export function displayContent(text: string, items: PendingAttachment[]) {
  const parts: string[] = [];
  if (text.trim()) parts.push(text.trim());
  for (const item of items) {
    if (item.kind === "image") parts.push(`[image: ${item.name}]`);
    else if (item.kind === "folder") parts.push(`[folder: ${item.name}]`);
    else parts.push(`[file: ${item.name}]`);
  }
  return parts.join("\n\n");
}

export type ParsedUserAttach = {
  kind: "image" | "file" | "folder";
  name: string;
};

export function parseUserContent(content: string): {
  text: string;
  attachments: ParsedUserAttach[];
} {
  const chunks = content.split(/\n\n(?=\[(?:image|file|folder): )/);
  const attachments: ParsedUserAttach[] = [];
  const textParts: string[] = [];

  for (const chunk of chunks) {
    const match = chunk.match(/^\[(image|file|folder):\s*([^\]]+)\]/);
    if (match) {
      attachments.push({
        kind: match[1] as ParsedUserAttach["kind"],
        name: match[2].trim(),
      });
      continue;
    }
    const trimmed = chunk.trim();
    if (trimmed) textParts.push(trimmed);
  }

  return { text: textParts.join("\n\n"), attachments };
}

export async function collectFromFileList(
  list: FileList | File[],
  currentCount: number,
): Promise<PendingAttachment[]> {
  const files = Array.from(list);
  const room = MAX_ATTACHMENTS - currentCount;
  if (room <= 0) throw new Error("TOO_MANY");
  const slice = files.slice(0, room);
  const out: PendingAttachment[] = [];
  for (const file of slice) {
    out.push(await fileToPending(file));
  }
  return out;
}

export async function collectFromDataTransfer(
  data: DataTransfer,
  currentCount: number,
): Promise<PendingAttachment[]> {
  const room = MAX_ATTACHMENTS - currentCount;
  if (room <= 0) throw new Error("TOO_MANY");

  const items = Array.from(data.items ?? []);
  const entries = items
    .map((item) => item.webkitGetAsEntry?.() ?? null)
    .filter((entry): entry is FileSystemEntry => Boolean(entry));

  if (entries.length > 0) {
    const out: PendingAttachment[] = [];
    for (const entry of entries) {
      if (out.length >= room) break;
      out.push(...(await readEntry(entry)));
    }
    return out.slice(0, room);
  }

  return collectFromFileList(data.files, currentCount);
}

export async function collectFromClipboard(
  event: ClipboardEvent,
  currentCount: number,
): Promise<PendingAttachment[]> {
  const room = MAX_ATTACHMENTS - currentCount;
  if (room <= 0) throw new Error("TOO_MANY");

  const files: File[] = [];
  const items = Array.from(event.clipboardData?.items ?? []);
  for (const item of items) {
    if (item.kind === "file") {
      const file = item.getAsFile();
      if (file) files.push(file);
    }
  }
  if (files.length === 0) return [];
  return collectFromFileList(files, currentCount);
}
