use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthStyle {
    Bearer,
    Anthropic,
    OptionalBearer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiStyle {
    OpenAiChat,
    AnthropicMessages,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMeta {
    pub id: String,
    pub name: String,
    pub default_base_url: String,
    pub auth_style: AuthStyle,
    pub api_style: ApiStyle,
    pub key_required: bool,
    pub default_model: String,
    pub docs_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    pub provider_id: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderStatus {
    pub meta: ProviderMeta,
    pub config: ProviderConfig,
    pub is_active: bool,
    pub configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveProviderInfo {
    pub provider_id: Option<String>,
    pub provider_name: Option<String>,
    pub model: Option<String>,
    pub configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProviderInput {
    pub provider_id: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub enabled: bool,
    pub set_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderTestResult {
    pub ok: bool,
    pub message: String,
}

pub fn is_configured(meta: &ProviderMeta, config: &ProviderConfig) -> bool {
    let model_ok = !config.model.trim().is_empty();
    if meta.key_required {
        !config.api_key.trim().is_empty() && model_ok
    } else {
        config.enabled && model_ok
    }
}

pub fn catalog() -> Vec<ProviderMeta> {
    vec![
        ProviderMeta {
            id: "cerebras".into(),
            name: "Cerebras".into(),
            default_base_url: "https://api.cerebras.ai/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "qwen-3.8-27b".into(),
            docs_url: "https://inference-docs.cerebras.ai/resources/openai".into(),
        },
        ProviderMeta {
            id: "groq".into(),
            name: "Groq".into(),
            default_base_url: "https://api.groq.com/openai/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "openai/gpt-oss-120b".into(),
            docs_url: "https://console.groq.com/docs/openai".into(),
        },
        ProviderMeta {
            id: "mistral".into(),
            name: "Mistral".into(),
            default_base_url: "https://api.mistral.ai/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "mistral-small-latest".into(),
            docs_url: "https://docs.mistral.ai/api/".into(),
        },
        ProviderMeta {
            id: "gemini".into(),
            name: "Gemini".into(),
            default_base_url: "https://generativelanguage.googleapis.com/v1beta/openai".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "gemini-2.0-flash".into(),
            docs_url: "https://ai.google.dev/gemini-api/docs/openai".into(),
        },
        ProviderMeta {
            id: "openai".into(),
            name: "OpenAI".into(),
            default_base_url: "https://api.openai.com/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "gpt-4o-mini".into(),
            docs_url: "https://platform.openai.com/docs/api-reference".into(),
        },
        ProviderMeta {
            id: "anthropic".into(),
            name: "Anthropic".into(),
            default_base_url: "https://api.anthropic.com".into(),
            auth_style: AuthStyle::Anthropic,
            api_style: ApiStyle::AnthropicMessages,
            key_required: true,
            default_model: "claude-3-5-sonnet-latest".into(),
            docs_url: "https://docs.anthropic.com/en/api/messages".into(),
        },
        ProviderMeta {
            id: "deepseek".into(),
            name: "DeepSeek".into(),
            default_base_url: "https://api.deepseek.com".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "deepseek-chat".into(),
            docs_url: "https://api-docs.deepseek.com/".into(),
        },
        ProviderMeta {
            id: "nvidia".into(),
            name: "NVIDIA".into(),
            default_base_url: "https://integrate.api.nvidia.com/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "meta/llama-3.1-8b-instruct".into(),
            docs_url: "https://docs.api.nvidia.com/nim/reference/llm-apis".into(),
        },
        ProviderMeta {
            id: "lmstudio".into(),
            name: "LM Studio".into(),
            default_base_url: "http://localhost:1234/v1".into(),
            auth_style: AuthStyle::OptionalBearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: false,
            default_model: "local-model".into(),
            docs_url: "https://lmstudio.ai/docs/developer/openai-compat".into(),
        },
        ProviderMeta {
            id: "ollama".into(),
            name: "Ollama".into(),
            default_base_url: "http://localhost:11434/v1".into(),
            auth_style: AuthStyle::OptionalBearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: false,
            default_model: "llama3.2".into(),
            docs_url: "https://docs.ollama.com/api/openai-compatibility".into(),
        },
        ProviderMeta {
            id: "grok".into(),
            name: "Grok (xAI)".into(),
            default_base_url: "https://api.x.ai/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "grok-2-latest".into(),
            docs_url: "https://docs.x.ai/docs".into(),
        },
        ProviderMeta {
            id: "aitunnel".into(),
            name: "AITUNNEL".into(),
            default_base_url: "https://api.aitunnel.ru/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "gpt-4o-mini".into(),
            docs_url: "https://aitunnel.ru/docs".into(),
        },
        ProviderMeta {
            id: "genapi".into(),
            name: "GenAPI".into(),
            default_base_url: "https://proxy.gen-api.ru/v1".into(),
            auth_style: AuthStyle::Bearer,
            api_style: ApiStyle::OpenAiChat,
            key_required: true,
            default_model: "gpt-4o-mini".into(),
            docs_url: "https://gen-api.ru/docs/openai-format".into(),
        },
    ]
}

pub fn find_meta(id: &str) -> Option<ProviderMeta> {
    catalog().into_iter().find(|p| p.id == id)
}
