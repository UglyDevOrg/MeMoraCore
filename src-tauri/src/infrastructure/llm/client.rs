use crate::domain::memory::ChatMessage;
use crate::domain::provider::{ApiStyle, AuthStyle, ProviderConfig, ProviderMeta, ProviderTestResult};
use serde_json::{json, Value};

fn join_url(base: &str, path: &str) -> String {
    let base = base.trim_end_matches('/');
    let path = path.trim_start_matches('/');
    format!("{base}/{path}")
}

fn build_headers(
    meta: &ProviderMeta,
    api_key: &str,
) -> Result<reqwest::header::HeaderMap, String> {
    use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION, CONTENT_TYPE};

    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    match meta.auth_style {
        AuthStyle::Bearer => {
            if api_key.trim().is_empty() {
                return Err("API-ключ обязателен для этого провайдера.".into());
            }
            let value = format!("Bearer {}", api_key.trim());
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&value).map_err(|e| e.to_string())?,
            );
        }
        AuthStyle::Anthropic => {
            if api_key.trim().is_empty() {
                return Err("API-ключ обязателен для Anthropic.".into());
            }
            headers.insert(
                HeaderName::from_static("x-api-key"),
                HeaderValue::from_str(api_key.trim()).map_err(|e| e.to_string())?,
            );
            headers.insert(
                HeaderName::from_static("anthropic-version"),
                HeaderValue::from_static("2023-06-01"),
            );
        }
        AuthStyle::OptionalBearer => {
            let key = if api_key.trim().is_empty() {
                "ollama"
            } else {
                api_key.trim()
            };
            let value = format!("Bearer {key}");
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&value).map_err(|e| e.to_string())?,
            );
        }
    }

    Ok(headers)
}

fn resolve_base(meta: &ProviderMeta, config: &ProviderConfig) -> String {
    let custom = config.base_url.trim();
    if custom.is_empty() {
        meta.default_base_url.clone()
    } else {
        custom.trim_end_matches('/').to_string()
    }
}

fn resolve_model(meta: &ProviderMeta, config: &ProviderConfig) -> String {
    let model = config.model.trim();
    if model.is_empty() {
        meta.default_model.clone()
    } else {
        model.to_string()
    }
}

pub async fn chat_ping(meta: &ProviderMeta, config: &ProviderConfig) -> Result<ProviderTestResult, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|e| e.to_string())?;

    let headers = build_headers(meta, &config.api_key)?;
    let base = resolve_base(meta, config);
    let model = resolve_model(meta, config);

    match meta.api_style {
        ApiStyle::OpenAiChat => {
            let url = join_url(&base, "chat/completions");
            let body = json!({
                "model": model,
                "messages": [{"role": "user", "content": "ping"}],
                "max_tokens": 8,
                "temperature": 0
            });
            let response = client
                .post(url)
                .headers(headers)
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Сеть: {e}"))?;
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if !status.is_success() {
                return Ok(ProviderTestResult {
                    ok: false,
                    message: format!("HTTP {}: {}", status.as_u16(), truncate(&text, 280)),
                });
            }
            Ok(ProviderTestResult {
                ok: true,
                message: format!("Подключение к {} успешно.", meta.name),
            })
        }
        ApiStyle::AnthropicMessages => {
            let url = join_url(&base, "v1/messages");
            let body = json!({
                "model": model,
                "max_tokens": 16,
                "messages": [{"role": "user", "content": "ping"}]
            });
            let response = client
                .post(url)
                .headers(headers)
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Сеть: {e}"))?;
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if !status.is_success() {
                return Ok(ProviderTestResult {
                    ok: false,
                    message: format!("HTTP {}: {}", status.as_u16(), truncate(&text, 280)),
                });
            }
            Ok(ProviderTestResult {
                ok: true,
                message: format!("Подключение к {} успешно.", meta.name),
            })
        }
    }
}

pub async fn chat_completion(
    meta: &ProviderMeta,
    config: &ProviderConfig,
    messages: &[ChatMessage],
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;

    let headers = build_headers(meta, &config.api_key)?;
    let base = resolve_base(meta, config);
    let model = resolve_model(meta, config);

    match meta.api_style {
        ApiStyle::OpenAiChat => {
            let url = join_url(&base, "chat/completions");
            let payload: Vec<Value> = messages.iter().map(openai_message).collect();
            let body = json!({
                "model": model,
                "messages": payload,
                "temperature": 0.4
            });
            let response = client
                .post(url)
                .headers(headers)
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Сеть: {e}"))?;
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(format!("HTTP {}: {}", status.as_u16(), truncate(&text, 280)));
            }
            let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            extract_openai_content(&value)
        }
        ApiStyle::AnthropicMessages => {
            let url = join_url(&base, "v1/messages");
            let mut system = String::new();
            let mut anthropic_messages: Vec<Value> = Vec::new();
            for message in messages {
                match message.role.as_str() {
                    "system" => {
                        if !system.is_empty() {
                            system.push('\n');
                        }
                        system.push_str(&message.content);
                    }
                    "user" | "assistant" => {
                        anthropic_messages.push(json!({
                            "role": message.role,
                            "content": anthropic_content(message)
                        }));
                    }
                    _ => {}
                }
            }
            let mut body = json!({
                "model": model,
                "max_tokens": 2048,
                "messages": anthropic_messages
            });
            if !system.is_empty() {
                body["system"] = Value::String(system);
            }
            let response = client
                .post(url)
                .headers(headers)
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Сеть: {e}"))?;
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(format!("HTTP {}: {}", status.as_u16(), truncate(&text, 280)));
            }
            let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            extract_anthropic_content(&value)
        }
    }
}

fn openai_message(message: &ChatMessage) -> Value {
    if message.images.is_empty() {
        return json!({
            "role": message.role,
            "content": message.content
        });
    }
    let mut parts = Vec::new();
    if !message.content.trim().is_empty() {
        parts.push(json!({
            "type": "text",
            "text": message.content
        }));
    }
    for image in &message.images {
        let mime = if image.mime.trim().is_empty() {
            "image/png"
        } else {
            image.mime.trim()
        };
        parts.push(json!({
            "type": "image_url",
            "image_url": {
                "url": format!("data:{mime};base64,{}", image.data)
            }
        }));
    }
    if parts.is_empty() {
        parts.push(json!({
            "type": "text",
            "text": "(image)"
        }));
    }
    json!({
        "role": message.role,
        "content": parts
    })
}

fn anthropic_content(message: &ChatMessage) -> Value {
    if message.images.is_empty() {
        return Value::String(message.content.clone());
    }
    let mut parts = Vec::new();
    if !message.content.trim().is_empty() {
        parts.push(json!({
            "type": "text",
            "text": message.content
        }));
    }
    for image in &message.images {
        let mime = if image.mime.trim().is_empty() {
            "image/png"
        } else {
            image.mime.trim()
        };
        parts.push(json!({
            "type": "image",
            "source": {
                "type": "base64",
                "media_type": mime,
                "data": image.data
            }
        }));
    }
    if parts.is_empty() {
        parts.push(json!({
            "type": "text",
            "text": "(image)"
        }));
    }
    Value::Array(parts)
}

fn extract_openai_content(value: &Value) -> Result<String, String> {
    value
        .get("choices")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Пустой ответ модели.".into())
}

fn extract_anthropic_content(value: &Value) -> Result<String, String> {
    let Some(arr) = value.get("content").and_then(|v| v.as_array()) else {
        return Err("Пустой ответ модели.".into());
    };
    let mut out = String::new();
    for item in arr {
        if item.get("type").and_then(|v| v.as_str()) != Some("text") {
            continue;
        }
        if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(text);
        }
    }
    let out = out.trim().to_string();
    if out.is_empty() {
        Err("Пустой ответ модели.".into())
    } else {
        Ok(out)
    }
}

pub async fn list_models(meta: &ProviderMeta, config: &ProviderConfig) -> Result<Vec<String>, String> {
    if matches!(meta.api_style, ApiStyle::AnthropicMessages) {
        return Ok(vec![
            "claude-3-5-sonnet-latest".into(),
            "claude-3-5-haiku-latest".into(),
            "claude-3-opus-latest".into(),
            "claude-sonnet-4-5".into(),
            "claude-opus-4-5".into(),
        ]);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let headers = build_headers(meta, &config.api_key)?;
    let base = resolve_base(meta, config);
    let url = join_url(&base, "models");
    let response = client
        .get(url)
        .headers(headers)
        .send()
        .await
        .map_err(|e| format!("Сеть: {e}"))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("HTTP {}: {}", status.as_u16(), truncate(&text, 280)));
    }

    let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut models = Vec::new();
    if let Some(arr) = value.get("data").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
                models.push(id.to_string());
            }
        }
    }
    models.sort();
    models.dedup();
    if models.is_empty() {
        models.push(resolve_model(meta, config));
    }
    Ok(models)
}

fn truncate(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        out.push('…');
    }
    out
}
