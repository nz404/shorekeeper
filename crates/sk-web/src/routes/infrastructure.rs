use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::util::{fail, str_field, valid_alias};
use crate::state::WebState;

pub async fn dashboard_summary_handler(State(state): State<WebState>) -> impl IntoResponse {
    let aliases = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .unwrap_or_default();
    let monitor_servers = sk_db::repo::alias::get_monitor_servers(&state.pool)
        .await
        .unwrap_or_default();
    let snmp_devices = sk_db::repo::snmp::get_snmp_devices(&state.pool)
        .await
        .unwrap_or_default();
    let ping_targets = sk_db::repo::ping::get_targets(&state.pool)
        .await
        .unwrap_or_default();
    let mood = state.mood_state.read().await.clone();
    let ai_status = state.ai.get_status(&state.pool).await.ok();

    Json(json!({
        "mood": mood,
        "ai": ai_status,
        "counts": {
            "aliases": aliases.len(),
            "monitoredServers": monitor_servers.len(),
            "snmpDevices": snmp_devices.len(),
            "pingTargets": ping_targets.len(),
        },
        "snmpDevices": snmp_devices,
        "pingTargets": ping_targets,
    }))
}

#[derive(Debug, Deserialize)]
pub struct InfraQuery {
    #[serde(rename = "includeReport")]
    pub include_report: Option<String>,
}

pub async fn infrastructure_handler(
    State(state): State<WebState>,
    Query(q): Query<InfraQuery>,
) -> Response {
    let (aliases, monitored, snmp) = tokio::join!(
        sk_db::repo::alias::get_all_aliases(&state.pool),
        sk_db::repo::alias::get_monitor_servers(&state.pool),
        sk_db::repo::snmp::get_snmp_devices(&state.pool),
    );

    let (aliases, monitored, snmp) = match (aliases, monitored, snmp) {
        (Ok(a), Ok(m), Ok(s)) => (a, m, s),
        _ => {
            return fail(
                StatusCode::SERVICE_UNAVAILABLE,
                "Data monitoring infrastruktur tidak tersedia.",
            )
        }
    };

    // Password / community / key SNMP tidak pernah dikirim ke browser.
    let aliases_json: Vec<Value> = aliases
        .into_iter()
        .map(
            |a| json!({ "alias": a.alias, "host": a.host, "port": a.port, "username": a.username }),
        )
        .collect();

    let snmp_json: Vec<Value> = snmp
        .into_iter()
        .map(|d| {
            json!({
                "id": d.id,
                "alias": d.alias,
                "host": d.host,
                "port": d.port,
                "version": d.version,
                "status": d.status,
                "sys_name": d.sys_name,
                "sys_descr": d.sys_descr,
                "uptime": d.uptime,
                "cpu_percent": d.cpu_percent,
                "memory_percent": d.memory_percent,
                "rx_rate": d.rx_rate,
                "tx_rate": d.tx_rate,
                "last_error": d.last_error,
                "last_check": d.last_check,
                "monitor_enabled": d.monitor_enabled,
            })
        })
        .collect();

    let report: Option<String> = if q.include_report.as_deref() == Some("false") {
        None
    } else {
        Some(sk_jobs::monitor::build_full_report(&state.pool, &state.ssh, &state.config).await)
    };

    Json(json!({
        "ok": true,
        "aliases": aliases_json,
        "monitoredAliases": monitored,
        "snmpDevices": snmp_json,
        "report": report,
    }))
    .into_response()
}

pub async fn set_monitor_server_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let alias = str_field(&body, "alias").trim().to_lowercase();
    let Some(enabled) = body.get("enabled").and_then(|v| v.as_bool()) else {
        return fail(
            StatusCode::BAD_REQUEST,
            "Alias atau status monitor tidak valid.",
        );
    };
    if !valid_alias(&alias) {
        return fail(
            StatusCode::BAD_REQUEST,
            "Alias atau status monitor tidak valid.",
        );
    }

    match sk_db::repo::alias::get_alias(&state.pool, &alias).await {
        Ok(Some(_)) => {}
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Alias SSH tidak ditemukan."),
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }

    let saved = if enabled {
        sk_db::repo::alias::add_monitor_server(&state.pool, &alias).await
    } else {
        sk_db::repo::alias::remove_monitor_server(&state.pool, &alias).await
    };

    match saved {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(_) => fail(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Pengaturan monitor server gagal disimpan.",
        ),
    }
}
