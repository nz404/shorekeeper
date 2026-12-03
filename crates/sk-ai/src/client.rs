use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sk_config::AppConfig;
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Konfigurasi AI tidak valid: {0}")]
    Config(String),

    #[error("API AI mengembalikan error: {0}")]
    Api(String),

    #[error("Database error: {0}")]
    Db(#[from] sk_db::DbError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIProviderStatus {
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub configured: bool,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct AIProviderResolved {
    pub provider: String,
    pub api_key: String,
    pub model: String,
    pub base_url: String,
}

pub struct AIService {
    http: Client,
    config: Arc<AppConfig>,
    base_urls: HashMap<&'static str, &'static str>,
}

impl AIService {
    pub fn new(config: Arc<AppConfig>) -> Self {
        let mut base_urls = HashMap::new();
        base_urls.insert("groq", "https://api.groq.com/openai/v1");
        base_urls.insert("openai", "https://api.openai.com/v1");
        base_urls.insert("openrouter", "https://openrouter.ai/api/v1");
        base_urls.insert("9router", "http://127.0.0.1:20128/v1");
        base_urls.insert(
            "gemini",
            "https://generativelanguage.googleapis.com/v1beta/openai/",
        );

        Self {
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .unwrap_or_default(),
            config,
            base_urls,
        }
    }

    /// Nama provider bawaan (selain "custom"), terurut.
    pub fn known_providers(&self) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = self.base_urls.keys().copied().collect();
        v.sort_unstable();
        v
    }

    pub async fn resolve_config(&self, pool: &MySqlPool) -> Result<AIProviderResolved, AiError> {
        let keys = ["ai_provider", "ai_api_key", "ai_model", "ai_base_url"];
        let stored = sk_db::repo::settings::get_settings_batch(pool, &keys).await?;

        let stored_provider = stored.get("ai_provider").cloned();
        let stored_api_key = stored.get("ai_api_key").cloned();
        let stored_model = stored.get("ai_model").cloned();
        let stored_base_url = stored.get("ai_base_url").cloned();

        let has_stored_config =
            stored_provider.is_some() || stored_model.is_some() || stored_base_url.is_some();

        let provider = stored_provider
            .unwrap_or_else(|| self.config.ai.provider.clone())
            .trim()
            .to_lowercase();

        let base_url = if let Some(b) = stored_base_url.filter(|s| !s.trim().is_empty()) {
            b.trim().to_string()
        } else if !has_stored_config && self.config.ai.base_url.is_some() {
            self.config.ai.base_url.clone().unwrap()
        } else if let Some(default_url) = self.base_urls.get(provider.as_str()) {
            default_url.to_string()
        } else {
            return Err(AiError::Config(format!(
                "AI provider '{provider}' tidak dikenal. Atur provider lewat menu admin atau AI_BASE_URL."
            )));
        };

        let api_key = if let Some(k) = stored_api_key.filter(|s| !s.trim().is_empty()) {
            k.trim().to_string()
        } else if let Some(ref k) = self.config.ai.api_key {
            k.trim().to_string()
        } else {
            return Err(AiError::Config(
                "API key AI belum diatur. Gunakan menu admin konfigurasi AI atau isi AI_API_KEY."
                    .to_string(),
            ));
        };

        let model = if let Some(m) = stored_model.filter(|s| !s.trim().is_empty()) {
            m.trim().to_string()
        } else if let Some(ref m) = self.config.ai.model {
            m.trim().to_string()
        } else {
            return Err(AiError::Config(
                "Model AI belum diatur. Gunakan menu admin konfigurasi AI atau isi AI_MODEL."
                    .to_string(),
            ));
        };

        Ok(AIProviderResolved {
            provider,
            api_key,
            model,
            base_url,
        })
    }

    pub async fn get_status(&self, pool: &MySqlPool) -> Result<AIProviderStatus, AiError> {
        let keys = ["ai_provider", "ai_api_key", "ai_model", "ai_base_url"];
        let stored = sk_db::repo::settings::get_settings_batch(pool, &keys).await?;

        let stored_provider = stored.get("ai_provider").cloned();
        let stored_api_key = stored.get("ai_api_key").cloned();
        let stored_model = stored.get("ai_model").cloned();
        let stored_base_url = stored.get("ai_base_url").cloned();

        let has_stored_config = stored_provider.is_some()
            || stored_api_key.is_some()
            || stored_model.is_some()
            || stored_base_url.is_some();

        let provider = stored_provider
            .unwrap_or_else(|| self.config.ai.provider.clone())
            .trim()
            .to_lowercase();

        let model = stored_model
            .or_else(|| self.config.ai.model.clone())
            .unwrap_or_else(|| "belum diatur".to_string());

        let base_url = if let Some(b) = stored_base_url.filter(|s| !s.trim().is_empty()) {
            b.trim().to_string()
        } else if !has_stored_config && self.config.ai.base_url.is_some() {
            self.config.ai.base_url.clone().unwrap()
        } else if let Some(default_url) = self.base_urls.get(provider.as_str()) {
            default_url.to_string()
        } else {
            "belum diatur".to_string()
        };

        let has_key = stored_api_key
            .or_else(|| self.config.ai.api_key.clone())
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false);

        let configured = has_key && model != "belum diatur" && base_url != "belum diatur";

        Ok(AIProviderStatus {
            provider,
            model,
            base_url,
            configured,
            source: if has_stored_config {
                "database".to_string()
            } else {
                "env".to_string()
            },
        })
    }

    pub async fn chat_completion(
        &self,
        pool: &MySqlPool,
        messages: &[ChatMessage],
        max_tokens: u32,
    ) -> Result<String, AiError> {
        let config = self.resolve_config(pool).await?;

        let endpoint = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
        let body = json!({
            "model": config.model,
            "messages": messages,
            "max_tokens": max_tokens,
        });

        let res = self
            .http
            .post(&endpoint)
            .header("Authorization", format!("Bearer {}", config.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        let status = res.status();
        if !status.is_success() {
            let err_text = res.text().await.unwrap_or_default();
            return Err(AiError::Api(format!(
                "HTTP {} dari {}: {}",
                status,
                endpoint,
                sk_config::truncate_utf8(&err_text, 300)
            )));
        }

        let resp_json: serde_json::Value = res.json().await?;
        let content = resp_json
            .get("choices")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("message"))
            .and_then(|msg| msg.get("content"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        // Balasan kosong sebelumnya lolos sebagai Ok(""): bot tidak mengirim apa pun dan
        // percakapan kosong tersimpan ke riwayat.
        if content.is_empty() {
            return Err(AiError::Api("AI mengembalikan respons kosong.".to_string()));
        }

        Ok(content)
    }
}
