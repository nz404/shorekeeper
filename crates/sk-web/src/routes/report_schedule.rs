use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{json, Value};

use super::util::fail;
use crate::state::WebState;

pub async fn get_report_schedule_handler(State(state): State<WebState>) -> Response {
    let s = state.report_schedules.read().await;
    Json(json!({
        "ok": true,
        "pagi": format!("{:02}:{:02}", s.pagi.hour, s.pagi.minute),
        "malam": format!("{:02}:{:02}", s.malam.hour, s.malam.minute),
    }))
    .into_response()
}

fn parse_hhmm(raw: &str) -> Option<(u32, u32)> {
    let (h, m) = raw.trim().split_once(':')?;
    let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
    (h <= 23 && m <= 59).then_some((h, m))
}

pub async fn set_report_schedule_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let pagi = body
        .get("pagi")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let malam = body
        .get("malam")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    // Validasi semua dulu supaya tidak tersimpan setengah-setengah.
    let pagi_t = match pagi.as_deref().map(parse_hhmm) {
        Some(None) => {
            return fail(
                StatusCode::BAD_REQUEST,
                "Format jam pagi tidak valid (HH:MM).",
            )
        }
        Some(Some(t)) => Some(t),
        None => None,
    };
    let malam_t = match malam.as_deref().map(parse_hhmm) {
        Some(None) => {
            return fail(
                StatusCode::BAD_REQUEST,
                "Format jam malam tidak valid (HH:MM).",
            )
        }
        Some(Some(t)) => Some(t),
        None => None,
    };

    {
        let mut w = state.report_schedules.write().await;
        if let Some((h, m)) = pagi_t {
            w.pagi.hour = h;
            w.pagi.minute = m;
        }
        if let Some((h, m)) = malam_t {
            w.malam.hour = h;
            w.malam.minute = m;
        }
    }
    // Disimpan agar bertahan setelah restart (dibaca load_report_schedule).
    if let Some((h, m)) = pagi_t {
        let _ = sk_db::repo::settings::set_setting(
            &state.pool,
            "report_pagi",
            &format!("{:02}:{:02}", h, m),
        )
        .await;
    }
    if let Some((h, m)) = malam_t {
        let _ = sk_db::repo::settings::set_setting(
            &state.pool,
            "report_malam",
            &format!("{:02}:{:02}", h, m),
        )
        .await;
    }

    Json(json!({ "ok": true })).into_response()
}
