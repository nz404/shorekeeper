use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::json;
use subtle::ConstantTimeEq;

use crate::state::{SessionInfo, WebState};

pub const SESSION_COOKIE_NAME: &str = "sk_session";

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: Option<String>,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthStatusResponse {
    pub authenticated: bool,
    pub auth_required: bool,
    pub username: Option<String>,
}

pub fn extract_client_ip(headers: &HeaderMap, trust_proxy: &str) -> String {
    let trust = trust_proxy.trim().eq_ignore_ascii_case("true")
        || trust_proxy.trim() == "1"
        || trust_proxy.trim().eq_ignore_ascii_case("loopback");

    if trust {
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            if let Some(first) = xff
                .split(',')
                .next()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                return first.to_string();
            }
        }
        if let Some(xri) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
            let trimmed = xri.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    "direct".to_string()
}

pub fn extract_session_token(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            let t = token.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    if let Some(cookie_hdr) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            let kv = part.trim();
            if let Some(val) = kv.strip_prefix(&format!("{}=", SESSION_COOKIE_NAME)) {
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

pub async fn require_auth(State(state): State<WebState>, req: Request, next: Next) -> Response {
    let Some(ref configured_pw) = state.config.web.password else {
        return next.run(req).await;
    };
    if configured_pw.is_empty() {
        return next.run(req).await;
    }

    let token = extract_session_token(req.headers());
    if let Some(tok) = token {
        let now = Utc::now();
        let sessions = state.sessions.read().await;
        if let Some(sess) = sessions.get(&tok) {
            if sess.expires_at > now {
                drop(sessions);
                return next.run(req).await;
            }
        }
    }

    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "Unauthorized", "message": "Silakan login terlebih dahulu." })),
    )
        .into_response()
}

pub async fn login_handler(
    State(state): State<WebState>,
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> Response {
    let _client_ip = extract_client_ip(&headers, &state.config.web.trust_proxy);
    let expected_user = state.config.web.admin_user.as_deref().unwrap_or("admin");

    if let Some(ref req_user) = payload.username {
        if !req_user.trim().is_empty() && req_user.trim() != expected_user {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "ok": false, "error": "Username atau password salah.", "message": "Username atau password salah." })),
            )
                .into_response();
        }
    }

    let Some(ref expected_pw) = state.config.web.password else {
        return (
            StatusCode::OK,
            Json(json!({ "ok": true, "username": expected_user })),
        )
            .into_response();
    };

    let pw_match = payload
        .password
        .as_bytes()
        .ct_eq(expected_pw.as_bytes())
        .unwrap_u8()
        == 1;
    if !pw_match {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "ok": false, "error": "Username atau password salah.", "message": "Username atau password salah." })),
        )
            .into_response();
    }

    let mut raw = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut raw);
    let token = hex::encode(raw);
    let now = Utc::now();

    {
        let mut sessions = state.sessions.write().await;
        sessions.insert(
            token.clone(),
            SessionInfo {
                username: expected_user.to_string(),
                created_at: now,
                expires_at: now + Duration::hours(24),
            },
        );
    }

    let cookie = format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400",
        SESSION_COOKIE_NAME, token
    );

    (
        StatusCode::OK,
        [(header::SET_COOKIE, cookie)],
        Json(json!({ "ok": true, "username": expected_user, "token": token })),
    )
        .into_response()
}

pub async fn logout_handler(State(state): State<WebState>, headers: HeaderMap) -> Response {
    if let Some(tok) = extract_session_token(&headers) {
        let mut sessions = state.sessions.write().await;
        sessions.remove(&tok);
    }
    let clear_cookie = format!("{}=; Path=/; HttpOnly; Max-Age=0", SESSION_COOKIE_NAME);
    (
        StatusCode::OK,
        [(header::SET_COOKIE, clear_cookie)],
        Json(json!({ "ok": true })),
    )
        .into_response()
}

pub async fn auth_status_handler(
    State(state): State<WebState>,
    headers: HeaderMap,
) -> Json<AuthStatusResponse> {
    let auth_required = state
        .config
        .web
        .password
        .as_ref()
        .map(|p| !p.is_empty())
        .unwrap_or(false);

    if !auth_required {
        return Json(AuthStatusResponse {
            authenticated: true,
            auth_required: false,
            username: Some(
                state
                    .config
                    .web
                    .admin_user
                    .clone()
                    .unwrap_or_else(|| "admin".to_string()),
            ),
        });
    }

    if let Some(tok) = extract_session_token(&headers) {
        let now = Utc::now();
        let sessions = state.sessions.read().await;
        if let Some(sess) = sessions.get(&tok) {
            if sess.expires_at > now {
                return Json(AuthStatusResponse {
                    authenticated: true,
                    auth_required: true,
                    username: Some(sess.username.clone()),
                });
            }
        }
    }

    Json(AuthStatusResponse {
        authenticated: false,
        auth_required: true,
        username: None,
    })
}

/// True jika request punya sesi valid, atau dashboard memang tidak diproteksi password.
pub async fn session_valid(state: &WebState, headers: &HeaderMap) -> bool {
    let protected = state
        .config
        .web
        .password
        .as_deref()
        .map(|p| !p.is_empty())
        .unwrap_or(false);
    if !protected {
        return true;
    }
    let Some(tok) = extract_session_token(headers) else {
        return false;
    };
    let sessions = state.sessions.read().await;
    sessions
        .get(&tok)
        .map(|s| s.expires_at > Utc::now())
        .unwrap_or(false)
}

/// Kompatibel dengan frontend lama: GET /api/verify -> { ok, role }.
pub async fn verify_handler(
    State(state): State<WebState>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    let ok = session_valid(&state, &headers).await;
    Json(json!({ "ok": ok, "role": if ok { Some("admin") } else { None } }))
}
