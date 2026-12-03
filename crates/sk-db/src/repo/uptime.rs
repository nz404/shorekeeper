use crate::error::DbError;
use crate::models::UptimeEvent;
use sqlx::MySqlPool;

pub async fn record_event(pool: &MySqlPool, alias: &str, is_online: bool) -> Result<(), DbError> {
    sqlx::query("INSERT INTO uptime_events (alias, status) VALUES (?, ?)")
        .bind(alias)
        .bind(if is_online { "up" } else { "down" })
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_history(
    pool: &MySqlPool,
    alias: &str,
    days: i32,
) -> Result<Vec<UptimeEvent>, DbError> {
    let rows: Vec<UptimeEvent> = sqlx::query_as(
        r#"SELECT id, alias, status, occurred_at
           FROM uptime_events
           WHERE alias = ?
             AND occurred_at >= DATE_SUB(NOW(), INTERVAL ? DAY)
           ORDER BY occurred_at DESC
           LIMIT 100"#,
    )
    .bind(alias)
    .bind(days)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}
