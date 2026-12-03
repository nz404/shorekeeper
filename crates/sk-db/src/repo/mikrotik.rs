use crate::error::DbError;
use crate::models::{MikrotikDevice, MikrotikStat};
use sqlx::MySqlPool;

pub async fn save_device(
    pool: &MySqlPool,
    alias: &str,
    host: &str,
    port: i32,
    user: &str,
    pass: &str,
) -> Result<bool, DbError> {
    let clean = alias.to_lowercase().trim().to_string();
    let res = sqlx::query(
        r#"INSERT INTO mikrotik_devices (alias, host, port, username, password) 
           VALUES (?, ?, ?, ?, ?) 
           ON DUPLICATE KEY UPDATE host=VALUES(host), port=VALUES(port), username=VALUES(username), password=VALUES(password)"#
    )
    .bind(clean)
    .bind(host)
    .bind(port)
    .bind(user)
    .bind(pass)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn update_device(
    pool: &MySqlPool,
    id: i32,
    alias: &str,
    host: &str,
    port: i32,
    user: &str,
    pass: &str,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE mikrotik_devices SET alias = ?, host = ?, port = ?, username = ?, password = ? WHERE id = ?"
    )
    .bind(alias.to_lowercase().trim())
    .bind(host.trim())
    .bind(port)
    .bind(user.trim())
    .bind(pass)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn delete_device(pool: &MySqlPool, id: i32) -> Result<bool, DbError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM mikrotik_stats WHERE device_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let res = sqlx::query("DELETE FROM mikrotik_devices WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(res.rows_affected() > 0)
}

pub async fn get_devices(pool: &MySqlPool) -> Result<Vec<MikrotikDevice>, DbError> {
    let rows: Vec<MikrotikDevice> = sqlx::query_as(
        "SELECT id, alias, host, port, username, password, last_cpu, last_uptime, status, rx_rate, tx_rate, last_check FROM mikrotik_devices"
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_device_by_id(
    pool: &MySqlPool,
    id: i32,
) -> Result<Option<MikrotikDevice>, DbError> {
    let res: Option<MikrotikDevice> = sqlx::query_as(
        "SELECT id, alias, host, port, username, password, last_cpu, last_uptime, status, rx_rate, tx_rate, last_check FROM mikrotik_devices WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub async fn update_status(
    pool: &MySqlPool,
    id: i32,
    cpu: i32,
    uptime: &str,
    status: &str,
    rx: &str,
    tx: &str,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE mikrotik_devices SET last_cpu = ?, last_uptime = ?, status = ?, rx_rate = ?, tx_rate = ?, last_check = NOW() WHERE id = ?"
    )
    .bind(cpu)
    .bind(uptime)
    .bind(status)
    .bind(rx)
    .bind(tx)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn save_history(
    pool: &MySqlPool,
    device_id: i32,
    rx: f32,
    tx: f32,
    cpu: i32,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO mikrotik_stats (device_id, rx_val, tx_val, cpu_val) VALUES (?, ?, ?, ?)",
    )
    .bind(device_id)
    .bind(rx)
    .bind(tx)
    .bind(cpu)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_stats(
    pool: &MySqlPool,
    device_id: i32,
    hours: i32,
) -> Result<Vec<MikrotikStat>, DbError> {
    let rows: Vec<MikrotikStat> = sqlx::query_as(
        r#"SELECT id, device_id, rx_val, tx_val, cpu_val, created_at 
           FROM mikrotik_stats 
           WHERE device_id = ? 
             AND created_at >= NOW() - INTERVAL ? HOUR 
           ORDER BY created_at ASC"#,
    )
    .bind(device_id)
    .bind(hours)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}
