use crate::domain::memory::ChatAttachment;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_ATTACHMENTS: usize = 12;
const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_FILE_CHARS: usize = 200_000;
const MAX_FOLDER_FILES: usize = 40;
const MAX_FOLDER_CHARS: usize = 200_000;

#[tauri::command]
pub fn prepare_chat_attachments(
    paths: Vec<String>,
    limit: Option<usize>,
) -> Result<Vec<ChatAttachment>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }

    let cap = limit.unwrap_or(MAX_ATTACHMENTS).min(MAX_ATTACHMENTS);
    if cap == 0 {
        return Err("Слишком много вложений (максимум 12).".into());
    }

    let mut out = Vec::new();
    for raw in paths.into_iter().take(cap) {
        let path = PathBuf::from(&raw);
        if !path.exists() {
            continue;
        }
        let meta = fs::metadata(&path)
            .map_err(|e| format!("Не удалось прочитать {}: {e}", path.display()))?;
        if meta.is_dir() {
            out.push(read_folder(&path)?);
        } else if meta.is_file() {
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file".into());
            out.push(read_file(&path, &name)?);
        }
        if out.len() >= cap {
            break;
        }
    }

    if out.is_empty() {
        return Err("Не удалось прочитать файлы из перетащенного пути.".into());
    }
    Ok(out)
}

fn read_folder(path: &Path) -> Result<ChatAttachment, String> {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "folder".into());

    let mut parts = Vec::new();
    let mut included = 0usize;
    let mut truncated = false;
    let mut total_chars = 0usize;

    walk_folder(
        path,
        path,
        &mut parts,
        &mut included,
        &mut truncated,
        &mut total_chars,
    )?;

    let mut data = if parts.is_empty() {
        "(папка пуста или файлы не прочитаны)".to_string()
    } else {
        parts.join("\n\n")
    };
    if truncated {
        data.push_str(&format!(
            "\n\n… (показаны первые {included} файлов, остальное пропущено)"
        ));
    }

    Ok(ChatAttachment {
        kind: "folder".into(),
        name,
        mime: "inode/directory".into(),
        data,
    })
}

fn walk_folder(
    root: &Path,
    current: &Path,
    parts: &mut Vec<String>,
    included: &mut usize,
    truncated: &mut bool,
    total_chars: &mut usize,
) -> Result<(), String> {
    if *included >= MAX_FOLDER_FILES || *total_chars >= MAX_FOLDER_CHARS {
        *truncated = true;
        return Ok(());
    }

    let meta = match fs::metadata(current) {
        Ok(meta) => meta,
        Err(_) => return Ok(()),
    };

    if meta.is_file() {
        let rel = current
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| {
                current
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "file".into())
            });
        let snippet = folder_file_snippet(current, &rel)?;
        *total_chars += snippet.chars().count();
        parts.push(snippet);
        *included += 1;
        if *included >= MAX_FOLDER_FILES || *total_chars >= MAX_FOLDER_CHARS {
            *truncated = true;
        }
        return Ok(());
    }

    if !meta.is_dir() {
        return Ok(());
    }

    let mut entries = match fs::read_dir(current) {
        Ok(rd) => rd.collect::<Result<Vec<_>, _>>().unwrap_or_default(),
        Err(_) => return Ok(()),
    };
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        if *included >= MAX_FOLDER_FILES || *total_chars >= MAX_FOLDER_CHARS {
            *truncated = true;
            break;
        }
        walk_folder(
            root,
            &entry.path(),
            parts,
            included,
            truncated,
            total_chars,
        )?;
    }
    Ok(())
}

fn folder_file_snippet(path: &Path, rel: &str) -> Result<String, String> {
    if is_image_path(path) {
        return Ok(format!("[image: {rel}]"));
    }

    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return Ok(format!("[file: {rel}]\n(не удалось прочитать)")),
    };

    if looks_binary(&bytes) {
        return Ok(format!(
            "[file: {rel}]\n(binary file, {} bytes)",
            bytes.len()
        ));
    }

    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    let keep = MAX_FOLDER_CHARS.min(8_000);
    if text.chars().count() > keep {
        text = text.chars().take(keep).collect::<String>() + "\n…";
    }
    Ok(format!("[file: {rel}]\n{text}"))
}

fn read_file(path: &Path, name: &str) -> Result<ChatAttachment, String> {
    let meta = fs::metadata(path).map_err(|e| format!("Не удалось прочитать {name}: {e}"))?;
    if is_image_path(path) {
        if meta.len() > MAX_IMAGE_BYTES {
            return Err(format!("Изображение слишком большое (максимум 5 МБ): {name}"));
        }
        let bytes = fs::read(path).map_err(|e| format!("Не удалось прочитать {name}: {e}"))?;
        return Ok(ChatAttachment {
            kind: "image".into(),
            name: name.to_string(),
            mime: image_mime(path),
            data: STANDARD.encode(bytes),
        });
    }

    let bytes = fs::read(path).map_err(|e| format!("Не удалось прочитать {name}: {e}"))?;
    if looks_binary(&bytes) {
        return Ok(ChatAttachment {
            kind: "file".into(),
            name: name.to_string(),
            mime: "application/octet-stream".into(),
            data: format!("(binary file, {} bytes — содержимое не прочитано)", meta.len()),
        });
    }

    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if text.chars().count() > MAX_FILE_CHARS {
        text = text.chars().take(MAX_FILE_CHARS).collect::<String>() + "\n…";
    }

    Ok(ChatAttachment {
        kind: "file".into(),
        name: name.to_string(),
        mime: "text/plain".into(),
        data: text,
    })
}

fn is_image_path(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp")
    )
}

fn image_mime(path: &Path) -> String {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png".into(),
        Some("jpg") | Some("jpeg") => "image/jpeg".into(),
        Some("gif") => "image/gif".into(),
        Some("webp") => "image/webp".into(),
        _ => "image/png".into(),
    }
}

fn looks_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(8192).any(|b| *b == 0)
}
