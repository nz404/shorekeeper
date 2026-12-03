use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::HeaderMap,
    response::Response,
};
use futures_util::stream::SplitSink;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tracing::error;

use sk_ai::client::ChatMessage;
use sk_ai::persona::shorekeeper_prompt;

use crate::auth::session_valid;
use crate::state::WebState;

type WsSender = SplitSink<WebSocket, Message>;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<WebState>,
    headers: HeaderMap,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state, headers))
}

async fn send_json(sender: &mut WsSender, value: Value) {
    let _ = sender.send(Message::Text(value.to_string().into())).await;
}

/// Protokol kompatibel dengan frontend lama:
/// client -> {type:"auth"} | {type:"chat", content} | {type:"action", action} | {type:"ping"}
/// server -> {type:"auth", ok, ...} | {type:"typing", status} | {type:"chat", role:"assistant", content}
///           | {type:"error", message} | {type:"pong"}
async fn handle_socket(socket: WebSocket, state: WebState, headers: HeaderMap) {
    let (mut sender, mut receiver) = socket.split();
    let mut authenticated = false;

    while let Some(Ok(msg)) = receiver.next().await {
        let Message::Text(text) = msg else { continue };
        let Ok(val) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let kind = val.get("type").and_then(|t| t.as_str()).unwrap_or("");

        match kind {
            "ping" => send_json(&mut sender, json!({ "type": "pong" })).await,

            "auth" => {
                if !session_valid(&state, &headers).await {
                    send_json(&mut sender, json!({ "type": "auth", "ok": false })).await;
                    break;
                }
                authenticated = true;
                let name = state.config.admin_name.clone();
                let mood = state.mood_state.read().await.clone();
                send_json(
                    &mut sender,
                    json!({
                        "type": "auth",
                        "ok": true,
                        "role": "admin",
                        "message": format!("Shorekeeper terhubung. Selamat datang kembali, Kak {}.", name),
                        "mood": mood.mood.as_str(),
                        "expression": mood.expression,
                        "moodLabel": mood.mood.label(),
                        "adminName": name,
                    }),
                )
                .await;
            }

            "chat" | "action" => {
                if !authenticated || !session_valid(&state, &headers).await {
                    send_json(
                        &mut sender,
                        json!({ "type": "error", "message": "Tidak terautentikasi." }),
                    )
                    .await;
                    break;
                }

                if kind == "action" {
                    let action = val
                        .get("action")
                        .and_then(|a| a.as_str())
                        .unwrap_or("")
                        .to_string();
                    send_json(&mut sender, json!({ "type": "typing", "status": true })).await;
                    let result = quick_actions::run_quick_action(&state, &action).await;
                    send_json(&mut sender, json!({ "type": "typing", "status": false })).await;
                    send_json(
                        &mut sender,
                        json!({ "type": "chat", "role": "assistant", "content": result }),
                    )
                    .await;
                    continue;
                }

                let content = val
                    .get("content")
                    .and_then(|c| c.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if content.is_empty() {
                    continue;
                }
                if content.len() > 4000 {
                    send_json(&mut sender, json!({ "type": "error", "message": "Pesan terlalu panjang (maksimal 4000 karakter)." })).await;
                    continue;
                }

                send_json(&mut sender, json!({ "type": "typing", "status": true })).await;

                let user_id: i64 = state.config.telegram.primary_chat_id.parse().unwrap_or(0);
                let history = sk_db::repo::chat::get_chat_context(&state.pool, user_id)
                    .await
                    .unwrap_or_default();

                let mut messages = vec![ChatMessage {
                    role: "system".to_string(),
                    content: shorekeeper_prompt(&state.config.admin_name),
                }];
                for h in history {
                    messages.push(ChatMessage {
                        role: h.role,
                        content: h.message,
                    });
                }
                messages.push(ChatMessage {
                    role: "user".to_string(),
                    content: content.clone(),
                });

                let result = state.ai.chat_completion(&state.pool, &messages, 1024).await;
                send_json(&mut sender, json!({ "type": "typing", "status": false })).await;

                match result {
                    Ok(reply) => {
                        let _ =
                            sk_db::repo::chat::save_chat(&state.pool, user_id, "user", &content)
                                .await;
                        let _ =
                            sk_db::repo::chat::save_chat(&state.pool, user_id, "assistant", &reply)
                                .await;
                        send_json(
                            &mut sender,
                            json!({ "type": "chat", "role": "assistant", "content": reply }),
                        )
                        .await;
                    }
                    Err(e) => {
                        error!("WS chat error: {}", e);
                        send_json(
                            &mut sender,
                            json!({ "type": "error", "message": format!("SK tidak dapat merespons AI: {}", e) }),
                        )
                        .await;
                    }
                }
            }

            _ => {}
        }
    }
}

mod quick_actions;
