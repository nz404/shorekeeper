use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::util::fail;
use crate::state::WebState;

#[derive(Debug, Deserialize)]
pub struct DaysQuery {
    pub days: Option<i32>,
}

pub async fn uptime_summary_handler(
    State(state): State<WebState>,
    Query(q): Query<DaysQuery>,
) -> Response {
    let days = q.days.unwrap_or(7).clamp(1, 90);
    let aliases: Vec<String> = match sk_db::repo::alias::get_all_aliases(&state.pool).await {
        Ok(list) => list.into_iter().map(|a| a.alias).collect(),
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let summary: Vec<Value> = state
        .uptime
        .get_summary(&state.pool, &aliases, days)
        .await
        .into_iter()
        .map(|s| {
            json!({
                "alias": s.alias,
                "uptimePct": s.uptime_pct,
                "lastDown": s.last_down,
                "isOnline": s.is_online,
                "events": s.events,
            })
        })
        .collect();

    Json(json!({ "ok": true, "summary": summary, "days": days })).into_response()
}

pub async fn uptime_alias_handler(
    State(state): State<WebState>,
    Path(alias): Path<String>,
    Query(q): Query<DaysQuery>,
) -> Response {
    let days = q.days.unwrap_or(7).clamp(1, 90);
    let pct = state
        .uptime
        .calculate_uptime_pct(&state.pool, &alias, days)
        .await;
    let events: Vec<Value> = sk_db::repo::uptime::get_history(&state.pool, &alias, days)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|e| json!({ "status": e.status, "occurred_at": e.occurred_at }))
        .collect();

    Json(json!({ "ok": true, "alias": alias, "uptimePct": pct, "events": events, "days": days }))
        .into_response()
}
