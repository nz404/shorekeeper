use crate::error::DbError;
use crate::models::{PingStatus, PingTarget};
use sqlx::MySqlPool;

pub async fn get_targets(pool: &MySqlPool) -> Result<Vec<PingTarget>, DbError> {
    let rows: Vec<PingTarget> = sqlx::query_as(
        "SELECT id, name, type, target, active, created_at FROM ping_targets WHERE active = 1 ORDER BY id ASC"
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn add_target(
    pool: &MySqlPool,
    name: &str,
    target_type: &str,
    target: &str,
) -> Result<i32, DbError> {
    let res = sqlx::query("INSERT INTO ping_targets (name, type, target) VALUES (?, ?, ?)")
        .bind(name)
        .bind(target_type)
        .bind(target)
        .execute(pool)
        .await?;

    Ok(res.last_insert_id() as i32)
}

pub async fn update_target(
    pool: &MySqlPool,
    id: i32,
    name: &str,
    target: &str,
) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE ping_targets SET name = ?, target = ? WHERE id = ? AND active = 1")
            .bind(name.trim())
            .bind(target.trim())
            .bind(id)
            .execute(pool)
            .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn remove_target(pool: &MySqlPool, id: i32) -> Result<bool, DbError> {
    let res = sqlx::query("UPDATE ping_targets SET active = 0 WHERE id = ? AND active = 1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn save_status(
    pool: &MySqlPool,
    target_id: i32,
    is_up: bool,
    latency_ms: Option<i32>,
) -> Result<(), DbError> {
    sqlx::query("INSERT INTO ping_status (target_id, is_up, latency_ms) VALUES (?, ?, ?)")
        .bind(target_id)
        .bind(if is_up { 1 } else { 0 })
        .bind(latency_ms)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_history(
    pool: &MySqlPool,
    target_id: i32,
    limit: i64,
) -> Result<Vec<PingStatus>, DbError> {
    let rows: Vec<PingStatus> = sqlx::query_as(
        "SELECT id, target_id, is_up, latency_ms, checked_at FROM ping_status WHERE target_id = ? ORDER BY checked_at DESC LIMIT ?"
    )
    .bind(target_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_history_hours(
    pool: &MySqlPool,
    target_id: i32,
    hours: i64,
) -> Result<Vec<PingStatus>, DbError> {
    let rows: Vec<PingStatus> = sqlx::query_as(
        "SELECT id, target_id, is_up, latency_ms, checked_at FROM ping_status WHERE target_id = ? AND checked_at >= DATE_SUB(NOW(), INTERVAL ? HOUR) ORDER BY checked_at ASC"
    )
    .bind(target_id)
    .bind(hours)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_latest_status(
    pool: &MySqlPool,
    target_id: i32,
) -> Result<Option<PingStatus>, DbError> {
    let res: Option<PingStatus> = sqlx::query_as(
        "SELECT id, target_id, is_up, latency_ms, checked_at FROM ping_status WHERE target_id = ? ORDER BY checked_at DESC LIMIT 1"
    )
    .bind(target_id)
    .fetch_optional(pool)
    .await?;

    Ok(res)
}
