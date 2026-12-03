//! Service health endpoint.

use axum::Json;
use serde_json::json;

pub async fn health_handler() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "shorekeeper-rust",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
