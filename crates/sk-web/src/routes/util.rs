//! Shared HTTP response and request-field helpers for API routes.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde_json::{json, Value};

pub(crate) use sk_config::valid_alias;

pub(crate) fn admin_user_id(state: &crate::state::WebState) -> i64 {
    state.config.telegram.primary_chat_id.parse().unwrap_or(0)
}

pub(crate) fn fail(status: StatusCode, message: impl Into<String>) -> Response {
    (
        status,
        Json(json!({ "ok": false, "message": message.into() })),
    )
        .into_response()
}

pub(crate) fn str_field(body: &Value, key: &str) -> String {
    body.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

pub(crate) fn port_field(body: &Value) -> Option<i32> {
    let p = match body.get("port") {
        Some(Value::Number(n)) => n.as_i64(),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }?;
    (1..=65535).contains(&p).then_some(p as i32)
}
