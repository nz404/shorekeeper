use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use serde_json::{json, Value};
use sk_infra::ping::PingChecker;

use super::util::{fail, str_field};
use crate::state::WebState;

pub async fn list_ping_handler(State(state): State<WebState>) -> impl IntoResponse {
    match sk_db::repo::ping::get_targets(&state.pool).await {
        Ok(list) => (StatusCode::OK, Json(json!(list))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct HoursQuery {
    pub hours: Option<i64>,
}

fn avg_i32(values: &[i32]) -> Option<i64> {
    if values.is_empty() {
        None
    } else {
        let sum: i64 = values.iter().map(|&v| v as i64).sum();
        Some((sum as f64 / values.len() as f64).round() as i64)
    }
}

pub async fn ping_dashboard_handler(
    State(state): State<WebState>,
    Query(q): Query<HoursQuery>,
) -> Response {
    let hours = q.hours.unwrap_or(24);
    if ![1, 6, 24, 168].contains(&hours) {
        return fail(StatusCode::BAD_REQUEST, "Rentang waktu tidak valid.");
    }

    let targets = match sk_db::repo::ping::get_targets(&state.pool).await {
        Ok(t) => t,
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let mut out: Vec<Value> = Vec::with_capacity(targets.len());
    for t in targets {
        let history = sk_db::repo::ping::get_history_hours(&state.pool, t.id, hours)
            .await
            .unwrap_or_default();
        let latest = sk_db::repo::ping::get_latest_status(&state.pool, t.id)
            .await
            .ok()
            .flatten();

        let successful = history.iter().filter(|s| s.is_up == 1).count();
        let success_latencies: Vec<i32> = history
            .iter()
            .filter(|s| s.is_up == 1)
            .filter_map(|s| s.latency_ms)
            .collect();

        let uptime_percent = if history.is_empty() {
            None
        } else {
            Some(((successful as f64 / history.len() as f64) * 10_000.0).round() / 100.0)
        };

        // Maksimum ~240 titik untuk grafik, sama seperti versi lama.
        let bucket_size = ((history.len() as f64 / 240.0).ceil() as usize).max(1);
        let samples: Vec<Value> = history
            .chunks(bucket_size)
            .map(|bucket| {
                let lats: Vec<i32> = bucket.iter().filter_map(|s| s.latency_ms).collect();
                json!({
                    "isUp": bucket.iter().all(|s| s.is_up == 1),
                    "latencyMs": avg_i32(&lats),
                    "checkedAt": bucket.last().and_then(|s| s.checked_at),
                })
            })
            .collect();

        out.push(json!({
            "id": t.id,
            "name": t.name,
            "type": t.r#type,
            "target": t.target,
            "isUp": latest.as_ref().map(|l| l.is_up == 1),
            "latencyMs": latest.as_ref().and_then(|l| l.latency_ms),
            "lastChecked": latest.as_ref().and_then(|l| l.checked_at),
            "uptimePercent": uptime_percent,
            "averageLatencyMs": avg_i32(&success_latencies),
            "samples": samples,
        }));
    }

    Json(json!({ "ok": true, "hours": hours, "targets": out })).into_response()
}

pub async fn add_ping_handler(State(state): State<WebState>, Json(body): Json<Value>) -> Response {
    let name = str_field(&body, "name").trim().to_string();
    let target_type = str_field(&body, "type");
    let target = str_field(&body, "target").trim().to_string();

    if target_type != "http" && target_type != "ip" {
        return fail(
            StatusCode::BAD_REQUEST,
            "Tipe target harus Web atau Monitoring host.",
        );
    }
    if let Some(err) = PingChecker::validate_input(&name, &target_type, &target) {
        return fail(StatusCode::BAD_REQUEST, err);
    }

    let id = match sk_db::repo::ping::add_target(&state.pool, &name, &target_type, &target).await {
        Ok(id) => id,
        Err(_) => return fail(StatusCode::INTERNAL_SERVER_ERROR, "Target gagal disimpan."),
    };

    let result = state.ping.check_target(&target_type, &target).await;
    let _ = sk_db::repo::ping::save_status(&state.pool, id, result.is_up, result.latency_ms).await;

    Json(json!({ "ok": true, "id": id, "isUp": result.is_up })).into_response()
}

pub async fn update_ping_handler(
    State(state): State<WebState>,
    Path(id): Path<i32>,
    Json(body): Json<Value>,
) -> Response {
    if id <= 0 {
        return fail(StatusCode::BAD_REQUEST, "ID target tidak valid.");
    }
    let current = match sk_db::repo::ping::get_targets(&state.pool).await {
        Ok(list) => list.into_iter().find(|t| t.id == id),
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let Some(current) = current else {
        return fail(StatusCode::NOT_FOUND, "Target tidak ditemukan.");
    };

    let name = str_field(&body, "name").trim().to_string();
    let target = str_field(&body, "target").trim().to_string();
    if let Some(err) = PingChecker::validate_input(&name, &current.r#type, &target) {
        return fail(StatusCode::BAD_REQUEST, err);
    }

    match sk_db::repo::ping::update_target(&state.pool, id, &name, &target).await {
        Ok(true) => {}
        _ => {
            return fail(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Target gagal diperbarui.",
            )
        }
    }

    let result = state.ping.check_target(&current.r#type, &target).await;
    let _ = sk_db::repo::ping::save_status(&state.pool, id, result.is_up, result.latency_ms).await;

    Json(json!({ "ok": true, "isUp": result.is_up })).into_response()
}

pub async fn delete_ping_handler(State(state): State<WebState>, Path(id): Path<i32>) -> Response {
    if id <= 0 {
        return fail(StatusCode::BAD_REQUEST, "ID target tidak valid.");
    }
    match sk_db::repo::ping::remove_target(&state.pool, id).await {
        Ok(true) => Json(json!({ "ok": true })).into_response(),
        _ => fail(
            StatusCode::NOT_FOUND,
            "Target tidak ditemukan atau sudah dihapus.",
        ),
    }
}
