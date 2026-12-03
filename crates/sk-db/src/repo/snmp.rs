use crate::error::DbError;
use crate::models::SnmpDevice;
use sqlx::MySqlPool;

pub async fn get_snmp_devices(pool: &MySqlPool) -> Result<Vec<SnmpDevice>, DbError> {
    let rows: Vec<SnmpDevice> = sqlx::query_as(
        r#"SELECT id, alias, host, port, version, community, v3_user, auth_protocol, auth_key,
                  priv_protocol, priv_key, status, sys_name, sys_descr, uptime, cpu_percent,
                  memory_percent, rx_rate, tx_rate, last_error, last_check, monitor_enabled, created_at
           FROM snmp_devices ORDER BY alias ASC"#
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_snmp_monitor_targets(pool: &MySqlPool) -> Result<Vec<SnmpDevice>, DbError> {
    let rows: Vec<SnmpDevice> = sqlx::query_as(
        r#"SELECT id, alias, host, port, version, community, v3_user, auth_protocol, auth_key,
                  priv_protocol, priv_key, status, sys_name, sys_descr, uptime, cpu_percent,
                  memory_percent, rx_rate, tx_rate, last_error, last_check, monitor_enabled, created_at
           FROM snmp_devices WHERE monitor_enabled = 1 ORDER BY alias ASC"#
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn set_snmp_device_monitoring(
    pool: &MySqlPool,
    id: i32,
    enabled: bool,
) -> Result<(), DbError> {
    sqlx::query("UPDATE snmp_devices SET monitor_enabled = ? WHERE id = ?")
        .bind(if enabled { 1 } else { 0 })
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_snmp_device_by_id(
    pool: &MySqlPool,
    id: i32,
) -> Result<Option<SnmpDevice>, DbError> {
    let res: Option<SnmpDevice> = sqlx::query_as(
        r#"SELECT id, alias, host, port, version, community, v3_user, auth_protocol, auth_key,
                  priv_protocol, priv_key, status, sys_name, sys_descr, uptime, cpu_percent,
                  memory_percent, rx_rate, tx_rate, last_error, last_check, monitor_enabled, created_at
           FROM snmp_devices WHERE id = ?"#
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub struct SnmpDeviceSaveInput<'a> {
    pub alias: &'a str,
    pub host: &'a str,
    pub port: i32,
    pub version: &'a str,
    pub community: &'a str,
    pub v3_user: &'a str,
    pub auth_protocol: &'a str,
    pub auth_key: &'a str,
    pub priv_protocol: &'a str,
    pub priv_key: &'a str,
}

pub async fn save_snmp_device(
    pool: &MySqlPool,
    input: SnmpDeviceSaveInput<'_>,
) -> Result<i32, DbError> {
    let clean_alias = input.alias.to_lowercase().trim().to_string();
    sqlx::query(
        r#"INSERT INTO snmp_devices
            (alias, host, port, version, community, v3_user, auth_protocol, auth_key, priv_protocol, priv_key)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON DUPLICATE KEY UPDATE host=VALUES(host), port=VALUES(port), version=VALUES(version),
            community=VALUES(community), v3_user=VALUES(v3_user), auth_protocol=VALUES(auth_protocol),
            auth_key=VALUES(auth_key), priv_protocol=VALUES(priv_protocol), priv_key=VALUES(priv_key)"#
    )
    .bind(&clean_alias)
    .bind(input.host)
    .bind(input.port)
    .bind(input.version)
    .bind(input.community)
    .bind(input.v3_user)
    .bind(input.auth_protocol)
    .bind(input.auth_key)
    .bind(input.priv_protocol)
    .bind(input.priv_key)
    .execute(pool)
    .await?;

    let row: (i32,) = sqlx::query_as("SELECT id FROM snmp_devices WHERE alias = ?")
        .bind(&clean_alias)
        .fetch_one(pool)
        .await?;

    Ok(row.0)
}

pub struct SnmpMetricsUpdate<'a> {
    pub sys_name: &'a str,
    pub sys_descr: Option<&'a str>,
    pub uptime: &'a str,
    pub cpu_percent: Option<u8>,
    pub memory_percent: Option<u8>,
    pub rx_rate: &'a str,
    pub tx_rate: &'a str,
}

pub async fn update_snmp_device_metrics(
    pool: &MySqlPool,
    id: i32,
    metrics: SnmpMetricsUpdate<'_>,
) -> Result<(), DbError> {
    sqlx::query(
        r#"UPDATE snmp_devices SET status='up', sys_name=?, sys_descr=?, uptime=?,
            cpu_percent=?, memory_percent=?, rx_rate=?, tx_rate=?, last_error=NULL, last_check=NOW()
         WHERE id=?"#,
    )
    .bind(metrics.sys_name)
    .bind(metrics.sys_descr)
    .bind(metrics.uptime)
    .bind(metrics.cpu_percent)
    .bind(metrics.memory_percent)
    .bind(metrics.rx_rate)
    .bind(metrics.tx_rate)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn mark_snmp_device_down(
    pool: &MySqlPool,
    id: i32,
    error_msg: &str,
) -> Result<(), DbError> {
    let err_slice = sk_config::truncate_utf8(error_msg, 500);
    sqlx::query("UPDATE snmp_devices SET status='down', last_error=?, last_check=NOW() WHERE id=?")
        .bind(err_slice)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_snmp_device(pool: &MySqlPool, id: i32) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM snmp_devices WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}
