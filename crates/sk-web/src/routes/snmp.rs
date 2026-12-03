use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{json, Value};

use super::util::{fail, port_field, str_field, valid_alias};
use crate::state::WebState;

pub async fn list_snmp_handler(State(state): State<WebState>) -> impl IntoResponse {
    match sk_db::repo::snmp::get_snmp_devices(&state.pool).await {
        Ok(list) => (StatusCode::OK, Json(json!(list))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn add_snmp_handler(State(state): State<WebState>, Json(body): Json<Value>) -> Response {
    let alias = str_field(&body, "alias").trim().to_lowercase();
    let host = str_field(&body, "host").trim().to_string();
    let version = str_field(&body, "version");
    let community = str_field(&body, "community");
    let v3_user = str_field(&body, "v3_user").trim().to_string();
    let auth_protocol = str_field(&body, "auth_protocol");
    let auth_key = str_field(&body, "auth_key");
    let priv_protocol = str_field(&body, "priv_protocol");
    let priv_key = str_field(&body, "priv_key");

    let Some(port) = port_field(&body) else {
        return fail(
            StatusCode::BAD_REQUEST,
            "Alias, host, port, atau versi SNMP tidak valid.",
        );
    };
    if !valid_alias(&alias)
        || host.is_empty()
        || host.len() > 255
        || host.chars().any(char::is_whitespace)
        || (version != "v2c" && version != "v3")
    {
        return fail(
            StatusCode::BAD_REQUEST,
            "Alias, host, port, atau versi SNMP tidak valid.",
        );
    }
    if version == "v2c" && (community.is_empty() || community.len() > 500) {
        return fail(
            StatusCode::BAD_REQUEST,
            "Community string SNMP v2c wajib diisi (maksimal 500 karakter).",
        );
    }
    if version == "v3"
        && (v3_user.is_empty()
            || v3_user.len() > 100
            || !matches!(auth_protocol.as_str(), "sha" | "sha256")
            || !matches!(priv_protocol.as_str(), "aes" | "aes256")
            || !(8..=500).contains(&auth_key.len())
            || !(8..=500).contains(&priv_key.len()))
    {
        return fail(
            StatusCode::BAD_REQUEST,
            "Konfigurasi SNMPv3 tidak valid. Username wajib diisi dan key auth/privacy minimal 8 karakter.",
        );
    }

    // Uji koneksi SEBELUM menyimpan (id 0 = perangkat sementara; snapshot trafik dibersihkan lagi).
    let params = sk_infra::snmp::SnmpConnectionParams {
        id: 0,
        host: host.clone(),
        port,
        version: version.clone(),
        community: community.clone(),
        v3_user: v3_user.clone(),
        auth_protocol: auth_protocol.clone(),
        auth_key: auth_key.clone(),
        priv_protocol: priv_protocol.clone(),
        priv_key: priv_key.clone(),
    };
    let tested = state.snmp.collect_metrics(&params).await;
    state.snmp.reset_snapshot(0).await;
    let metrics = match tested {
        Ok(m) => m,
        Err(e) => return fail(StatusCode::BAD_REQUEST, e.to_string()),
    };

    let input = sk_db::repo::snmp::SnmpDeviceSaveInput {
        alias: &alias,
        host: &host,
        port,
        version: &version,
        community: &community,
        v3_user: &v3_user,
        auth_protocol: &auth_protocol,
        auth_key: &auth_key,
        priv_protocol: &priv_protocol,
        priv_key: &priv_key,
    };
    let id = match sk_db::repo::snmp::save_snmp_device(&state.pool, input).await {
        Ok(id) => id,
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    // Simpan metrik pertama supaya dashboard langsung menampilkan status "up".
    let rx = metrics
        .rx_mbps
        .map(|v| format!("{:.2} Mbps", v))
        .unwrap_or_else(|| "0 Mbps".to_string());
    let tx = metrics
        .tx_mbps
        .map(|v| format!("{:.2} Mbps", v))
        .unwrap_or_else(|| "0 Mbps".to_string());
    let update = sk_db::repo::snmp::SnmpMetricsUpdate {
        sys_name: &metrics.sys_name,
        sys_descr: metrics.sys_descr.as_deref(),
        uptime: &metrics.uptime,
        cpu_percent: metrics.cpu_percent,
        memory_percent: metrics.memory_percent,
        rx_rate: &rx,
        tx_rate: &tx,
    };
    let _ = sk_db::repo::snmp::update_snmp_device_metrics(&state.pool, id, update).await;

    Json(json!({ "ok": true, "id": id })).into_response()
}

pub async fn toggle_snmp_handler(
    State(state): State<WebState>,
    Path(id): Path<i32>,
    Json(body): Json<Value>,
) -> Response {
    let Some(enabled) = body.get("enabled").and_then(|v| v.as_bool()) else {
        return fail(
            StatusCode::BAD_REQUEST,
            "ID perangkat atau status monitor tidak valid.",
        );
    };
    if id < 1 {
        return fail(
            StatusCode::BAD_REQUEST,
            "ID perangkat atau status monitor tidak valid.",
        );
    }
    match sk_db::repo::snmp::get_snmp_device_by_id(&state.pool, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Perangkat SNMP tidak ditemukan."),
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
    match sk_db::repo::snmp::set_snmp_device_monitoring(&state.pool, id, enabled).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn delete_snmp_handler(State(state): State<WebState>, Path(id): Path<i32>) -> Response {
    if id < 1 {
        return fail(StatusCode::BAD_REQUEST, "ID perangkat tidak valid.");
    }
    match sk_db::repo::snmp::delete_snmp_device(&state.pool, id).await {
        Ok(true) => {
            state.snmp.reset_snapshot(id).await;
            Json(json!({ "ok": true })).into_response()
        }
        Ok(false) => fail(StatusCode::NOT_FOUND, "Perangkat SNMP tidak ditemukan."),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}
