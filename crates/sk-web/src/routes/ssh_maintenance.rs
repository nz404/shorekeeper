use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{json, Value};

use super::util::fail;
use crate::state::WebState;

pub async fn get_maintenance_config_handler(State(state): State<WebState>) -> impl IntoResponse {
    match sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool).await {
        Ok(cfg) => (StatusCode::OK, Json(json!(cfg))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e })),
        )
            .into_response(),
    }
}

pub async fn get_maintenance_runs_handler(State(state): State<WebState>) -> impl IntoResponse {
    match sk_db::repo::maintenance::get_runs(&state.pool, None, 20).await {
        Ok(runs) => (StatusCode::OK, Json(json!(runs))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

fn run_to_json(r: &sk_db::models::SshMaintenanceRun) -> Value {
    json!({
        "id": r.id,
        "run_id": r.run_id,
        "alias": r.alias,
        "status": r.status,
        "output": r.output,
        "started_at": r.started_at,
        "completed_at": r.completed_at,
        "created_at": r.created_at,
    })
}

pub async fn maintenance_overview_handler(State(state): State<WebState>) -> Response {
    let aliases = match sk_db::repo::alias::get_all_aliases(&state.pool).await {
        Ok(list) => list,
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let config = match sk_jobs::ssh_maintenance::get_ssh_maintenance_config(&state.pool).await {
        Ok(c) => c,
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    let runs = sk_db::repo::maintenance::get_runs(&state.pool, None, 30)
        .await
        .unwrap_or_default();

    let aliases_json: Vec<Value> = aliases
        .into_iter()
        .map(
            |a| json!({ "alias": a.alias, "host": a.host, "port": a.port, "username": a.username }),
        )
        .collect();
    let schedule = format!(
        "Setiap {} hari pukul 03:00 (zona waktu server Shorekeeper)",
        config.interval_days
    );

    Json(json!({
        "ok": true,
        "aliases": aliases_json,
        "config": config,
        "runs": runs.iter().map(run_to_json).collect::<Vec<_>>(),
        "schedule": schedule,
    }))
    .into_response()
}

pub async fn maintenance_runs_handler(State(state): State<WebState>) -> Response {
    let runs = sk_db::repo::maintenance::get_runs(&state.pool, None, 30)
        .await
        .unwrap_or_default();
    Json(json!({ "ok": true, "runs": runs.iter().map(run_to_json).collect::<Vec<_>>() }))
        .into_response()
}

pub async fn maintenance_run_detail_handler(
    State(state): State<WebState>,
    Path(run_id): Path<String>,
) -> Response {
    let runs = sk_db::repo::maintenance::get_runs(&state.pool, Some(&run_id), 100)
        .await
        .unwrap_or_default();
    if runs.is_empty() {
        return fail(StatusCode::NOT_FOUND, "Batch maintenance tidak ditemukan.");
    }
    Json(json!({ "ok": true, "runs": runs.iter().map(run_to_json).collect::<Vec<_>>() }))
        .into_response()
}

/// Normalisasi + validasi daftar alias dari body ke alias yang terdaftar.
async fn normalized_known_aliases(
    state: &WebState,
    raw: Option<&Value>,
    max: usize,
) -> Result<Vec<String>, &'static str> {
    let arr = raw
        .and_then(|v| v.as_array())
        .ok_or("Daftar alias tidak valid.")?;
    if arr.len() > max {
        return Err("Terlalu banyak alias dipilih.");
    }
    let mut out: Vec<String> = Vec::new();
    for item in arr {
        let a = item
            .as_str()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .ok_or("Daftar alias tidak valid.")?;
        if !out.contains(&a) {
            out.push(a);
        }
    }
    let known: Vec<String> = sk_db::repo::alias::get_all_aliases(&state.pool)
        .await
        .map_err(|_| "Gagal membaca daftar alias.")?
        .into_iter()
        .map(|a| a.alias.to_lowercase())
        .collect();
    if out.iter().any(|a| !known.contains(a)) {
        return Err("Pilihan berisi alias SSH yang tidak terdaftar.");
    }
    Ok(out)
}

pub async fn maintenance_save_config_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let Some(enabled) = body.get("enabled").and_then(|v| v.as_bool()) else {
        return fail(
            StatusCode::BAD_REQUEST,
            "Konfigurasi jadwal atau daftar alias tidak valid.",
        );
    };
    let interval_days = body
        .get("intervalDays")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if !(1..=365).contains(&interval_days) {
        return fail(
            StatusCode::BAD_REQUEST,
            "Konfigurasi jadwal atau daftar alias tidak valid.",
        );
    }
    let aliases = match normalized_known_aliases(&state, body.get("selectedAliases"), 20).await {
        Ok(a) => a,
        Err(m) => return fail(StatusCode::BAD_REQUEST, m),
    };
    if enabled && aliases.is_empty() {
        return fail(
            StatusCode::BAD_REQUEST,
            "Pilih minimal satu alias sebelum mengaktifkan jadwal.",
        );
    }

    let cfg = sk_jobs::ssh_maintenance::MaintenanceConfigDto {
        enabled,
        aliases,
        interval_days: interval_days as i32,
        last_run_at: None,
    };
    match sk_jobs::ssh_maintenance::save_ssh_maintenance_config(&state.pool, &cfg).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}

pub async fn maintenance_run_handler(
    State(state): State<WebState>,
    Json(body): Json<Value>,
) -> Response {
    let aliases = match normalized_known_aliases(&state, body.get("aliases"), 20).await {
        Ok(a) if !a.is_empty() => a,
        Ok(_) => {
            return fail(
                StatusCode::BAD_REQUEST,
                "Pilih antara 1 sampai 20 alias SSH.",
            )
        }
        Err(m) => return fail(StatusCode::BAD_REQUEST, m),
    };

    match sk_jobs::ssh_maintenance::start_ssh_package_upgrade(
        state.pool.clone(),
        state.ssh.clone(),
        aliases,
    )
    .await
    {
        Ok(run_id) => Json(json!({ "ok": true, "runId": run_id })).into_response(),
        Err(e) => fail(StatusCode::CONFLICT, e),
    }
}
