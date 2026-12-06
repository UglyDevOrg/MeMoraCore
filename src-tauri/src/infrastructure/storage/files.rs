use crate::domain::file::NewStoredFile;
use crate::domain::memory::ChatAttachment;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use uuid::Uuid;

pub fn persist_attachment(
    attachments_dir: &Path,
    attachment: &ChatAttachment,
) -> Result<(NewStoredFile, Vec<u8>), String> {
    let id = Uuid::new_v4().to_string();
    let kind = attachment.kind.trim();
    if kind != "image" && kind != "file" && kind != "folder" {
        return Err(format!("Неизвестный тип вложения: {kind}"));
    }

    let name = {
        let trimmed = attachment.name.trim();
        if trimmed.is_empty() {
            "file".to_string()
        } else {
            trimmed.to_string()
        }
    };

    let (bytes, mime, ext) = match kind {
        "image" => {
            let bytes = STANDARD
                .decode(attachment.data.trim())
                .map_err(|e| format!("Не удалось декодировать изображение {name}: {e}"))?;
            let mime = if attachment.mime.trim().is_empty() {
                "image/png".to_string()
            } else {
                attachment.mime.trim().to_string()
            };
            let ext = ext_for_mime(&mime).unwrap_or("bin");
            (bytes, mime, ext)
        }
        _ => {
            let text = attachment.data.as_bytes().to_vec();
            let mime = if attachment.mime.trim().is_empty() {
                if kind == "folder" {
                    "inode/directory".to_string()
                } else {
                    "text/plain".to_string()
                }
            } else {
                attachment.mime.trim().to_string()
            };
            let ext = if kind == "folder" { "txt" } else { "txt" };
            (text, mime, ext)
        }
    };

    let rel_path = format!("{id}.{ext}");
    let abs = attachments_dir.join(&rel_path);
    fs::write(&abs, &bytes).map_err(|e| format!("Не удалось сохранить файл {name}: {e}"))?;

    let sha256 = hex_sha256(&bytes);
    Ok((
        NewStoredFile {
            id,
            kind: kind.to_string(),
            name,
            mime,
            size_bytes: bytes.len() as i64,
            sha256,
            rel_path,
        },
        bytes,
    ))
}

pub fn remove_file_bytes(attachments_dir: &Path, rel_path: &str) -> Result<(), String> {
    let abs = attachments_dir.join(rel_path);
    if abs.exists() {
        fs::remove_file(&abs).map_err(|e| format!("Не удалось удалить файл: {e}"))?;
    }
    Ok(())
}

fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn ext_for_mime(mime: &str) -> Option<&'static str> {
    match mime {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        "text/plain" => Some("txt"),
        "inode/directory" => Some("txt"),
        _ => None,
    }
}
