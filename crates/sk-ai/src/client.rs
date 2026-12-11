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

fn extract_reply(body: &str) -> Result<String, String> {
    let body = body.trim_start_matches('\u{feff}').trim();
    if body.is_empty() {
        return Err("Response body is empty; expected JSON or an SSE data stream.".to_string());
    }

    match serde_json::from_str::<serde_json::Value>(body) {
        Ok(value) => {
            if let Some(error) = value.get("error") {
                let message = error
                    .get("message")
                    .and_then(|message| message.as_str())
                    .unwrap_or_else(|| error.as_str().unwrap_or("Unknown API error"));
                return Err(format!("API provider error: {}", message.trim()));
            }

            let content = value
                .get("choices")
                .and_then(|choices| choices.as_array())
                .and_then(|choices| choices.first())
                .and_then(|choice| choice.get("message"))
                .and_then(|message| message.get("content"));

            return Ok(match content {
                Some(serde_json::Value::String(text)) => text.trim().to_string(),
                Some(serde_json::Value::Array(parts)) => parts
                    .iter()
                    .filter_map(|part| part.get("text").and_then(|text| text.as_str()))
                    .collect::<String>(),
                _ => String::new(),
            });
        }
        Err(normal_json_error) => {
            let has_sse = body.lines().any(|line| line.trim().starts_with("data:"));
            if !has_sse {
                return Err(format!(
                    "Response body is not valid JSON: {}",
                    normal_json_error
                ));
            }
        }
    }

    let mut reply = String::new();
    for line in body.lines() {
        let line = line.trim();
        let Some(payload) = line.strip_prefix("data:") else {
            continue;
        };
        let payload = payload.trim();
        if payload.is_empty() || payload == "[DONE]" {
            continue;
        }

        let value: serde_json::Value = match serde_json::from_str(payload) {
            Ok(value) => value,
            Err(error) => {
                return Err(format!("SSE data line is not valid JSON: {}", error));
            }
        };

        if let Some(error) = value.get("error") {
            let message = error
                .get("message")
                .and_then(|message| message.as_str())
                .unwrap_or_else(|| error.as_str().unwrap_or("Unknown API error"));
            return Err(format!("API provider error: {}", message.trim()));
        }

        if let Some(choice) = value
            .get("choices")
            .and_then(|choices| choices.as_array())
            .and_then(|choices| choices.first())
        {
            let delta = choice
                .get("delta")
                .and_then(|delta| delta.get("content"))
                .and_then(|content| content.as_str());
            if let Some(delta) = delta {
                reply.push_str(delta);
                continue;
            }

            if let Some(message_content) = choice
                .get("message")
                .and_then(|message| message.get("content"))
            {
                match message_content {
                    serde_json::Value::String(text) => reply.push_str(text),
                    serde_json::Value::Array(parts) => {
                        for part in parts {
                            if let Some(text) = part.get("text").and_then(|text| text.as_str()) {
                                reply.push_str(text);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(reply)
}

fn redact_api_key(value: &str, api_key: &str) -> String {
    if api_key.is_empty() {
        value.to_string()
    } else {
        value.replace(api_key, "[REDACTED]")
    }
}

fn response_snippet(body: &str, api_key: &str) -> String {
    let safe_body = redact_api_key(body, api_key);
    sk_config::truncate_utf8(&safe_body, 200).to_string()
}

fn format_parse_error(
    status: reqwest::StatusCode,
    content_type: &str,
    endpoint: &str,
    body: &str,
    api_key: &str,
    parse_error: &str,
) -> String {
    let endpoint = redact_api_key(endpoint, api_key);
    let snippet = response_snippet(body, api_key);
    let parse_error = redact_api_key(parse_error, api_key);
    format!(
        "HTTP {}, content-type: {}, endpoint: {}, body: {}. {} Make sure the Base URL is correct and ends with /v1. Likely causes: Base URL missing /v1; a reverse proxy or login/challenge page returning HTML with HTTP 200; wrong scheme or port (http vs https); the server answering with an SSE stream; wrong API key (401/403).",
        status, content_type, endpoint, snippet, parse_error
    )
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
            "stream": false,
        });

        let res = self
            .http
            .post(&endpoint)
            .header("Authorization", format!("Bearer {}", config.api_key))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .json(&body)
            .send()
            .await?;

        let status = res.status();
        let content_type = res
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("unknown")
            .to_string();

        if !status.is_success() {
            let err_text = res.text().await.unwrap_or_default();
            let snippet = response_snippet(&err_text, &config.api_key);
            let safe_endpoint = redact_api_key(&endpoint, &config.api_key);
            return Err(AiError::Api(format!(
                "HTTP {}, content-type: {}, endpoint: {}, body: {}",
                status, content_type, safe_endpoint, snippet
            )));
        }

        let response_body = res.text().await?;
        let content = match extract_reply(&response_body) {
            Ok(content) => content,
            Err(parse_error) => {
                return Err(AiError::Api(format_parse_error(
                    status,
                    &content_type,
                    &endpoint,
                    &response_body,
                    &config.api_key,
                    &parse_error,
                )));
            }
        };

        // Balasan kosong sebelumnya lolos sebagai Ok(""): bot tidak mengirim apa pun dan
        // percakapan kosong tersimpan ke riwayat.
        if content.is_empty() {
            let snippet = response_snippet(&response_body, &config.api_key);
            let safe_endpoint = redact_api_key(&endpoint, &config.api_key);
            return Err(AiError::Api(format!(
                "AI returned an empty reply. HTTP {}, content-type: {}, endpoint: {}, body: {}",
                status, content_type, safe_endpoint, snippet
            )));
        }

        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_reply, format_parse_error};

    #[test]
    fn extract_plain_openai_json() {
        let body = r#"{"choices":[{"message":{"content":"Hello from 9router"}}]}"#;
        assert_eq!(extract_reply(body).unwrap(), "Hello from 9router");
    }

    #[test]
    fn extract_content_part_array() {
        let body = r#"{"choices":[{"message":{"content":[{"type":"text","text":"Hello "},{"type":"text","text":"world"}]}}]}"#;
        assert_eq!(extract_reply(body).unwrap(), "Hello world");
    }

    #[test]
    fn extract_sse_chunks_and_done() {
        let body = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n\
data: {\"choices\":[{\"delta\":{\"content\":\"from \"}}]}\n\
data: {\"choices\":[{\"delta\":{\"content\":\"SSE\"}}]}\n\
data: [DONE]";
        assert_eq!(extract_reply(body).unwrap(), "Hello from SSE");
    }

    #[test]
    fn extract_sse_final_non_delta_message() {
        let body = "data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\
data: {\"choices\":[{\"message\":{\"content\":\"final response\"}}]}";
        assert_eq!(extract_reply(body).unwrap(), "partialfinal response");
    }

    #[test]
    fn extract_error_object() {
        let body = r#"{"error":{"message":"Invalid API key","type":"auth_error"}}"#;
        assert_eq!(
            extract_reply(body).unwrap_err(),
            "API provider error: Invalid API key"
        );
    }

    #[test]
    fn extract_html_reports_not_valid_json() {
        let body = "<!doctype html><html><body>Dashboard</body></html>";
        let error = extract_reply(body).unwrap_err();
        assert!(
            error.contains("not valid JSON"),
            "unexpected error: {error}"
        );
        assert_eq!(
            error,
            "Response body is not valid JSON: expected value at line 1 column 1"
        );
    }

    #[test]
    fn html_parse_error_includes_hint_and_body_prefix() {
        let body = "<!doctype html><html><body>Dashboard</body></html>";
        let parse_error = extract_reply(body).unwrap_err();
        let error = format_parse_error(
            reqwest::StatusCode::OK,
            "text/html",
            "https://router.example/v1/chat/completions",
            body,
            "",
            &parse_error,
        );

        assert_eq!(
            error,
            "HTTP 200 OK, content-type: text/html, endpoint: https://router.example/v1/chat/completions, body: <!doctype html><html><body>Dashboard</body></html>. Response body is not valid JSON: expected value at line 1 column 1 Make sure the Base URL is correct and ends with /v1. Likely causes: Base URL missing /v1; a reverse proxy or login/challenge page returning HTML with HTTP 200; wrong scheme or port (http vs https); the server answering with an SSE stream; wrong API key (401/403)."
        );
    }

    #[test]
    fn extract_empty_body() {
        let error = extract_reply("   ").unwrap_err();
        assert!(error.contains("empty"));
    }

    #[test]
    fn extract_bom_prefixed_json() {
        let body = "\u{feff} {\"choices\":[{\"message\":{\"content\":\"BOM works\"}}]} ";
        assert_eq!(extract_reply(body).unwrap(), "BOM works");
    }

    #[test]
    fn extract_reasoning_content_null_returns_empty() {
        let body = r#"{"choices":[{"message":{"content":null,"reasoning":"thinking"}}]}"#;
        assert_eq!(extract_reply(body).unwrap(), "");
    }
}
