/// Handles web authentication and session validation.
pub mod auth;
/// Registers and implements the HTTP API routes.
pub mod routes;
/// Defines shared state for web handlers.
pub mod state;
/// Handles dashboard WebSocket connections and actions.
pub mod ws;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;

pub use state::WebState;

pub fn build_router(state: WebState) -> Router {
    let static_service =
        ServeDir::new("web-public").not_found_service(ServeFile::new("web-public/index.html"));

    Router::new()
        .nest("/api", routes::api_router(state.clone()))
        .route("/ws", get(ws::ws_handler))
        .fallback_service(static_service)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

pub async fn start_web_server(state: WebState) -> Result<(), std::io::Error> {
    let port = state.config.web.port;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let app = build_router(state);

    info!("🌐 Web Dashboard aktif di http://0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await
}
