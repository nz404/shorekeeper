use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{json, Value};
use sk_infra::ssh::SshConfig;

use super::util::{fail, str_field};
use crate::state::WebState;

// Sama seperti versi Node: kegagalan dilaporkan sebagai HTTP 200 dengan { ok: false, message }.

fn docker_fail(message: impl Into<String>) -> Response {
    Json(json!({ "ok": false, "message": message.into() })).into_response()
}

async fn ssh_config_for_alias(state: &WebState, alias: &str) -> Option<SshConfig> {
    let server = sk_db::repo::alias::get_alias(&state.pool, &alias.trim().to_lowercase())
        .await
        .ok()
        .flatten()?;
    Some(SshConfig::from_server_alias(&server, Some(15_000)))
}

pub async fn docker_servers_handler(State(state): State<WebState>) -> Response {
    match sk_db::repo::alias::get_all_aliases(&state.pool).await {
        Ok(list) => {
            let aliases: Vec<Value> = list
                .into_iter()
                .map(|a| json!({ "alias": a.alias, "host": a.host, "port": a.port, "username": a.username }))
                .collect();
            Json(json!({ "ok": true, "aliases": aliases })).into_response()
        }
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn docker_containers_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let alias = str_field(&body, "alias");
    let Some(cfg) = ssh_config_for_alias(&state, &alias).await else {
        return docker_fail("Server tidak ditemukan");
    };
    let result = sk_infra::docker::DockerService::list_containers(&state.ssh, &cfg, &alias).await;
    match result.error {
        Some(err) => docker_fail(err),
        None => Json(json!({ "ok": true, "containers": result.containers })).into_response(),
    }
}

pub async fn docker_action_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let alias = str_field(&body, "alias");
    let container_id = str_field(&body, "containerId");
    let action = str_field(&body, "action");
    let Some(cfg) = ssh_config_for_alias(&state, &alias).await else {
        return docker_fail("Server tidak ditemukan");
    };
    match sk_infra::docker::DockerService::control_container(
        &state.ssh,
        &cfg,
        &container_id,
        &action,
    )
    .await
    {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => docker_fail(e.to_string()),
    }
}

pub async fn docker_logs_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let alias = str_field(&body, "alias");
    let container_id = str_field(&body, "containerId");
    let Some(cfg) = ssh_config_for_alias(&state, &alias).await else {
        return docker_fail("Server tidak ditemukan");
    };
    match sk_infra::docker::DockerService::get_container_logs(&state.ssh, &cfg, &container_id, 100)
        .await
    {
        Ok(logs) => Json(json!({ "ok": true, "logs": logs })).into_response(),
        Err(e) => docker_fail(e.to_string()),
    }
}
