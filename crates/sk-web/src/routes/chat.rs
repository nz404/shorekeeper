//! Web chat API endpoint.

use axum::{extract::State, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;

use sk_ai::client::ChatMessage;
use sk_ai::persona::shorekeeper_prompt;

use crate::state::WebState;

#[derive(Debug, Deserialize)]
pub struct WebChatRequest {
    pub message: String,
}

pub async fn web_chat_handler(
    State(state): State<WebState>,
    Json(payload): Json<WebChatRequest>,
) -> impl IntoResponse {
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: shorekeeper_prompt(&state.config.admin_name),
        },
        ChatMessage {
            role: "user".to_string(),
            content: payload.message,
        },
    ];

    match state.ai.chat_completion(&state.pool, &messages, 1024).await {
        Ok(reply) => (axum::http::StatusCode::OK, Json(json!({ "reply": reply }))).into_response(),
        Err(e) => (
            axum::http::StatusCode::BAD_GATEWAY,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}
