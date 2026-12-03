//! Current mood state API endpoint.

use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;

use crate::state::WebState;

/// Compatibel dengan frontend lama: GET /api/mood.
pub async fn mood_handler(State(state): State<WebState>) -> impl IntoResponse {
    let m = state.mood_state.read().await.clone();
    Json(json!({
        "ok": true,
        "mood": m.mood.as_str(),
        "expression": m.expression,
        "reason": m.reason,
        "label": m.mood.label(),
    }))
}
