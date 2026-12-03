use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use chrono::{DateTime, NaiveDateTime, Utc};
use chrono_tz::Tz;
use serde_json::{json, Value};

use super::util::{admin_user_id, fail, str_field};
use crate::state::WebState;

/// Frontend mengirim `new Date(...).toISOString()` (UTC). Reminder disimpan sebagai waktu lokal
/// zona TIMEZONE aplikasi (sama seperti parser Telegram dan job reminder).
fn parse_remind_at(state: &WebState, raw: &str) -> Option<NaiveDateTime> {
    let tz: Tz = state
        .config
        .timezone
        .parse()
        .unwrap_or(chrono_tz::Asia::Jakarta);
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw.trim()) {
        return Some(dt.with_timezone(&Utc).with_timezone(&tz).naive_local());
    }
    // Fallback: "YYYY-MM-DDTHH:MM[:SS]" tanpa zona dianggap sudah waktu lokal.
    NaiveDateTime::parse_from_str(raw.trim(), "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(raw.trim(), "%Y-%m-%dT%H:%M"))
        .ok()
}

fn valid_repeat(r: &str) -> bool {
    matches!(r, "none" | "daily" | "weekly")
}

pub async fn list_reminders_handler(State(state): State<WebState>) -> Response {
    match sk_db::repo::reminder::get_active_reminders(&state.pool, admin_user_id(&state)).await {
        Ok(list) => Json(json!({ "ok": true, "reminders": list })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn add_reminder_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let message = str_field(&body, "message").trim().to_string();
    let remind_raw = str_field(&body, "remindAt");
    let repeat = body
        .get("repeatType")
        .and_then(|v| v.as_str())
        .unwrap_or("none")
        .to_string();

    if message.is_empty() || remind_raw.is_empty() {
        return fail(StatusCode::BAD_REQUEST, "message dan remindAt wajib diisi.");
    }
    if message.len() > 1000 || !valid_repeat(&repeat) {
        return fail(
            StatusCode::BAD_REQUEST,
            "Pesan terlalu panjang atau tipe pengulangan tidak valid.",
        );
    }
    let Some(remind_at) = parse_remind_at(&state, &remind_raw) else {
        return fail(
            StatusCode::BAD_REQUEST,
            "Format waktu remindAt tidak valid.",
        );
    };

    match sk_db::repo::reminder::add_reminder(
        &state.pool,
        admin_user_id(&state),
        &message,
        remind_at,
        &repeat,
    )
    .await
    {
        Ok(id) => Json(json!({ "ok": true, "id": id })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn update_reminder_handler(
    State(state): State<WebState>,
    Path(id): Path<i32>,
    Json(body): Json<Value>,
) -> Response {
    let message = body
        .get("message")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let repeat = body
        .get("repeatType")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());
    let remind_at = match body
        .get("remindAt")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        Some(raw) => match parse_remind_at(&state, raw) {
            Some(dt) => Some(dt),
            None => {
                return fail(
                    StatusCode::BAD_REQUEST,
                    "Format waktu remindAt tidak valid.",
                )
            }
        },
        None => None,
    };

    if message.is_none() && remind_at.is_none() && repeat.is_none() {
        return fail(StatusCode::BAD_REQUEST, "Tidak ada yang diubah.");
    }
    if let Some(ref r) = repeat {
        if !valid_repeat(r) {
            return fail(StatusCode::BAD_REQUEST, "Tipe pengulangan tidak valid.");
        }
    }

    match sk_db::repo::reminder::update_reminder_full(
        &state.pool,
        id,
        admin_user_id(&state),
        message.as_deref(),
        remind_at,
        repeat.as_deref(),
    )
    .await
    {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn delete_reminder_handler(
    State(state): State<WebState>,
    Path(id): Path<i32>,
) -> Response {
    match sk_db::repo::reminder::delete_reminder(&state.pool, id, admin_user_id(&state)).await {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}
