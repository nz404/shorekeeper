use crate::error::DbError;
use crate::models::{SshAuditLog, SshHostKey};
use sqlx::MySqlPool;

pub async fn get_host_key(
    pool: &MySqlPool,
    host: &str,
    port: i32,
) -> Result<Option<SshHostKey>, DbError> {
    let res: Option<SshHostKey> = sqlx::query_as(
        "SELECT host, port, fingerprint, first_seen_at FROM ssh_host_keys WHERE host = ? AND port = ?"
    )
    .bind(host)
    .bind(port)
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub async fn set_host_key(
    pool: &MySqlPool,
    host: &str,
    port: i32,
    fingerprint: &str,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO ssh_host_keys (host, port, fingerprint) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE fingerprint = VALUES(fingerprint)"
    )
    .bind(host)
    .bind(port)
    .bind(fingerprint)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn reset_host_key(pool: &MySqlPool, host: &str, port: i32) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM ssh_host_keys WHERE host = ? AND port = ?")
        .bind(host)
        .bind(port)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn log_ssh_command(
    pool: &MySqlPool,
    user_id: &str,
    channel: &str,
    alias: &str,
    command: &str,
    status: &str,
    output_bytes: i32,
) -> Result<i64, DbError> {
    let res = sqlx::query(
        r#"INSERT INTO ssh_audit_logs (user_id, channel, alias, command, status, output_bytes)
           VALUES (?, ?, ?, ?, ?, ?)"#,
    )
    .bind(user_id)
    .bind(channel)
    .bind(alias)
    .bind(command)
    .bind(status)
    .bind(output_bytes)
    .execute(pool)
    .await?;

    Ok(res.last_insert_id() as i64)
}

pub async fn get_recent_audit_logs(
    pool: &MySqlPool,
    limit: i64,
) -> Result<Vec<SshAuditLog>, DbError> {
    let rows: Vec<SshAuditLog> = sqlx::query_as(
        r#"SELECT id, user_id, channel, alias, command, status, output_bytes, executed_at
           FROM ssh_audit_logs ORDER BY id DESC LIMIT ?"#,
    )
    .bind(limit.clamp(1, 100))
    .fetch_all(pool)
    .await?;

    Ok(rows)
}
