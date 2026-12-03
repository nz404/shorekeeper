use crate::error::DbError;
use crate::models::{SshMaintenanceConfig, SshMaintenanceRun};
use sqlx::MySqlPool;

pub async fn get_config(pool: &MySqlPool) -> Result<Option<SshMaintenanceConfig>, DbError> {
    let res: Option<SshMaintenanceConfig> = sqlx::query_as(
        "SELECT id, enabled, selected_aliases, interval_days, last_run_at, updated_at FROM ssh_maintenance_config WHERE id = 1"
    )
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub async fn save_config(
    pool: &MySqlPool,
    enabled: bool,
    aliases_json: &str,
    interval_days: i32,
) -> Result<(), DbError> {
    sqlx::query(
        r#"INSERT INTO ssh_maintenance_config (id, enabled, selected_aliases, interval_days, last_run_at)
         VALUES (1, ?, ?, ?, IF(?, NOW(), NULL))
         ON DUPLICATE KEY UPDATE
           last_run_at = CASE WHEN enabled = 0 AND VALUES(enabled) = 1 THEN NOW() ELSE last_run_at END,
           enabled = VALUES(enabled),
           selected_aliases = VALUES(selected_aliases),
           interval_days = VALUES(interval_days)"#
    )
    .bind(if enabled { 1 } else { 0 })
    .bind(aliases_json)
    .bind(interval_days)
    .bind(if enabled { 1 } else { 0 })
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_runs(
    pool: &MySqlPool,
    run_id: Option<&str>,
    limit: i64,
) -> Result<Vec<SshMaintenanceRun>, DbError> {
    let bounded = limit.clamp(1, 100);
    let rows: Vec<SshMaintenanceRun> = if let Some(id) = run_id {
        sqlx::query_as(
            "SELECT id, run_id, alias, status, output, started_at, completed_at, created_at FROM ssh_maintenance_runs WHERE run_id = ? ORDER BY id ASC"
        )
        .bind(id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, run_id, alias, status, output, started_at, completed_at, created_at FROM ssh_maintenance_runs ORDER BY id DESC LIMIT ?"
        )
        .bind(bounded)
        .fetch_all(pool)
        .await?
    };

    Ok(rows)
}

pub async fn insert_run(pool: &MySqlPool, run_id: &str, alias: &str) -> Result<i64, DbError> {
    let res = sqlx::query(
        "INSERT INTO ssh_maintenance_runs (run_id, alias, status) VALUES (?, ?, 'queued')",
    )
    .bind(run_id)
    .bind(alias)
    .execute(pool)
    .await?;

    Ok(res.last_insert_id() as i64)
}

pub async fn update_run_started(pool: &MySqlPool, run_row_id: i64) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE ssh_maintenance_runs SET status = 'running', started_at = NOW() WHERE id = ?",
    )
    .bind(run_row_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_run_finished(
    pool: &MySqlPool,
    run_row_id: i64,
    success: bool,
    output: &str,
) -> Result<(), DbError> {
    let out_slice = sk_config::truncate_utf8(output, 60_000);
    sqlx::query(
        "UPDATE ssh_maintenance_runs SET status = ?, output = ?, completed_at = NOW() WHERE id = ?",
    )
    .bind(if success { "success" } else { "failed" })
    .bind(out_slice)
    .bind(run_row_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn touch_config_last_run(pool: &MySqlPool) -> Result<(), DbError> {
    sqlx::query("UPDATE ssh_maintenance_config SET last_run_at = NOW() WHERE id = 1")
        .execute(pool)
        .await?;
    Ok(())
}
