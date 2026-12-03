use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{json, Value};

use super::util::{fail, port_field, str_field};
use crate::state::WebState;

pub async fn list_pve_clusters_handler(State(state): State<WebState>) -> Response {
    match sk_db::repo::proxmox::get_all_clusters(&state.pool).await {
        Ok(list) => {
            // Secret/token tidak pernah dikirim ke browser.
            let clusters: Vec<Value> = list
                .into_iter()
                .map(|c| json!({ "id": c.id, "name": c.name, "host": c.host, "port": c.port, "user": c.user }))
                .collect();
            Json(json!({ "ok": true, "clusters": clusters })).into_response()
        }
        Err(e) => fail(
            StatusCode::SERVICE_UNAVAILABLE,
            format!("Daftar cluster Proxmox tidak tersedia: {e}"),
        ),
    }
}

fn pve_from_body(body: &Value) -> Option<sk_infra::proxmox::PveCluster> {
    let name = str_field(body, "name").trim().to_string();
    let host = str_field(body, "host").trim().to_string();
    let user = str_field(body, "user").trim().to_string();
    let secret = str_field(body, "secret");
    let port = port_field(body)?;
    if name.is_empty()
        || name.len() > 100
        || host.is_empty()
        || host.len() > 255
        || host.chars().any(char::is_whitespace)
        || user.is_empty()
        || user.len() > 100
        || secret.is_empty()
        || secret.len() > 500
    {
        return None;
    }
    Some(sk_infra::proxmox::PveCluster {
        id: 0,
        name,
        host,
        port,
        user,
        token_id: "shorekeeper".to_string(),
        secret: secret.clone(),
        token_secret: secret,
    })
}

pub async fn add_pve_cluster_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let Some(cluster) = pve_from_body(&body) else {
        return fail(
            StatusCode::BAD_REQUEST,
            "Semua field wajib diisi dengan nilai yang valid.",
        );
    };

    // Uji koneksi dulu, baru simpan (sama seperti versi Node).
    let version = match state.proxmox.test_connection(&cluster).await {
        Ok(v) => v,
        Err(e) => return fail(StatusCode::BAD_REQUEST, format!("Koneksi gagal: {e}")),
    };

    match sk_db::repo::proxmox::add_cluster(
        &state.pool,
        &cluster.name,
        &cluster.host,
        cluster.port,
        &cluster.user,
        &cluster.secret,
    )
    .await
    {
        Ok(id) => Json(json!({ "ok": true, "id": id, "version": version })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn test_pve_cluster_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let Some(cluster) = pve_from_body(&body) else {
        return Json(
            json!({ "ok": false, "msg": "Semua field wajib diisi dengan nilai yang valid." }),
        )
        .into_response();
    };
    match state.proxmox.test_connection(&cluster).await {
        Ok(v) => Json(json!({ "ok": true, "msg": v })).into_response(),
        Err(e) => Json(json!({ "ok": false, "msg": e.to_string() })).into_response(),
    }
}

pub async fn delete_pve_cluster_handler(
    State(state): State<WebState>,
    Path(id): Path<i32>,
) -> Response {
    match sk_db::repo::proxmox::remove_cluster(&state.pool, id).await {
        Ok(ok) => Json(json!({ "ok": ok })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// Menggantikan handler lama yang mengembalikan array polos; frontend membaca `{ ok, resources }`.
pub async fn pve_resources_handler(State(state): State<WebState>) -> Response {
    let clusters: Vec<sk_infra::proxmox::PveCluster> =
        sk_db::repo::proxmox::get_all_clusters(&state.pool)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect();

    match state.proxmox.get_resources(&clusters).await {
        Ok(resources) => Json(json!({ "ok": true, "resources": resources })).into_response(),
        Err(e) => fail(
            StatusCode::SERVICE_UNAVAILABLE,
            format!("Resource Proxmox tidak tersedia: {e}"),
        ),
    }
}
