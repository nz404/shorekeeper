use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde_json::{json, Value};
use sk_infra::ssh::SshConfig;

use super::util::{fail, str_field};
use crate::state::WebState;

pub async fn list_aliases_handler(State(state): State<WebState>) -> impl IntoResponse {
    match sk_db::repo::alias::get_all_aliases(&state.pool).await {
        Ok(list) => {
            let safe: Vec<_> = list
                .into_iter()
                .map(|a| {
                    json!({
                        "alias": a.alias,
                        "host": a.host,
                        "port": a.port,
                        "username": a.username,
                    })
                })
                .collect();
            (StatusCode::OK, Json(json!(safe))).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn delete_alias_handler(
    State(state): State<WebState>,
    Path(alias): Path<String>,
) -> impl IntoResponse {
    match sk_db::repo::alias::remove_alias(&state.pool, &alias).await {
        Ok(true) => (StatusCode::OK, Json(json!({ "ok": true }))).into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Alias tidak ditemukan" })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn add_ssh_alias_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let alias = str_field(&body, "alias").trim().to_lowercase();
    let host = str_field(&body, "host").trim().to_string();
    let username = str_field(&body, "username").trim().to_string();
    let password = str_field(&body, "password");
    let port = match body.get("port") {
        Some(Value::Number(n)) => n.as_i64(),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
    .unwrap_or(0);

    if !sk_config::valid_alias(&alias)
        || host.is_empty()
        || host.len() > 255
        || host.chars().any(char::is_whitespace)
        || !(1..=65535).contains(&port)
        || username.is_empty()
        || username.len() > 100
        || password.is_empty()
        || password.len() > 255
    {
        return fail(
            StatusCode::BAD_REQUEST,
            "Alias, host, port, username, atau password tidak valid.",
        );
    }

    let cfg = SshConfig {
        host: host.clone(),
        port: port as i32,
        username: username.clone(),
        password: password.clone(),
        ready_timeout_ms: Some(15_000),
    };

    // Verifikasi koneksi dulu (sama seperti versi Node), baru simpan.
    let info = match state.ssh.identify_linux_host(&cfg).await {
        Ok(info) => info,
        Err(e) => return fail(StatusCode::BAD_REQUEST, e.to_string()),
    };

    match sk_db::repo::alias::add_alias(
        &state.pool,
        &alias,
        &host,
        port as i32,
        &username,
        &password,
    )
    .await
    {
        Ok(true) => Json(json!({
            "ok": true,
            "distribution": info.distribution,
            "packageManager": info.package_manager,
        }))
        .into_response(),
        _ => fail(
            StatusCode::CONFLICT,
            "Alias sudah digunakan atau gagal disimpan.",
        ),
    }
}

pub async fn delete_ssh_alias_handler(
    State(state): State<WebState>,
    Path(alias): Path<String>,
) -> Response {
    let alias = alias.trim().to_lowercase();
    if !sk_config::valid_alias(&alias) {
        return fail(StatusCode::BAD_REQUEST, "Alias SSH tidak valid.");
    }

    match sk_db::repo::alias::get_alias(&state.pool, &alias).await {
        Ok(Some(_)) => {}
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Alias SSH tidak ditemukan."),
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }

    let _ = sk_db::repo::alias::cleanup_alias_references(&state.pool, &alias).await;

    match sk_db::repo::alias::remove_alias(&state.pool, &alias).await {
        Ok(true) => Json(json!({ "ok": true })).into_response(),
        _ => fail(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Alias SSH gagal dihapus.",
        ),
    }
}
