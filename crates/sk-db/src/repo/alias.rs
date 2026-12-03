use crate::error::DbError;
use crate::models::ServerAlias;
use sqlx::MySqlPool;

pub async fn add_alias(
    pool: &MySqlPool,
    alias: &str,
    host: &str,
    port: i32,
    user: &str,
    pass: &str,
) -> Result<bool, DbError> {
    let clean_alias = alias.to_lowercase().trim().to_string();
    let res = sqlx::query(
        "INSERT INTO server_aliases (alias, host, port, username, password) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(clean_alias)
    .bind(host)
    .bind(port)
    .bind(user)
    .bind(pass)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn update_alias(
    pool: &MySqlPool,
    current_alias: &str,
    new_alias: &str,
    host: &str,
    port: i32,
    user: &str,
    pass: &str,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE server_aliases SET alias = ?, host = ?, port = ?, username = ?, password = ? WHERE alias = ?"
    )
    .bind(new_alias.to_lowercase().trim())
    .bind(host)
    .bind(port)
    .bind(user)
    .bind(pass)
    .bind(current_alias.to_lowercase().trim())
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn get_alias(pool: &MySqlPool, alias: &str) -> Result<Option<ServerAlias>, DbError> {
    let res: Option<ServerAlias> = sqlx::query_as(
        "SELECT alias, host, port, username, password FROM server_aliases WHERE alias = ?",
    )
    .bind(alias.to_lowercase().trim())
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub async fn remove_alias(pool: &MySqlPool, alias: &str) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM server_aliases WHERE alias = ?")
        .bind(alias.to_lowercase().trim())
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn get_all_aliases(pool: &MySqlPool) -> Result<Vec<ServerAlias>, DbError> {
    let rows: Vec<ServerAlias> = sqlx::query_as(
        "SELECT alias, host, port, username, password FROM server_aliases ORDER BY alias ASC",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn import_aliases(
    pool: &MySqlPool,
    aliases: &[serde_json::Value],
) -> Result<bool, DbError> {
    let mut tx = pool.begin().await?;
    for a in aliases {
        let alias = a.get("alias").and_then(|v| v.as_str()).unwrap_or("");
        let host = a.get("host").and_then(|v| v.as_str()).unwrap_or("");
        let port = a.get("port").and_then(|v| v.as_i64()).unwrap_or(22) as i32;
        let user = a.get("username").and_then(|v| v.as_str()).unwrap_or("");
        let pass = a.get("password").and_then(|v| v.as_str()).unwrap_or("");

        sqlx::query(
            "INSERT INTO server_aliases (alias, host, port, username, password) VALUES (?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE host=VALUES(host), port=VALUES(port), username=VALUES(username), password=VALUES(password)"
        )
        .bind(alias.to_lowercase().trim())
        .bind(host)
        .bind(port)
        .bind(user)
        .bind(pass)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(true)
}

// Monitor servers
pub async fn get_monitor_servers(pool: &MySqlPool) -> Result<Vec<String>, DbError> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT alias FROM monitor_servers")
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(|(a,)| a).collect())
}

pub async fn add_monitor_server(pool: &MySqlPool, alias: &str) -> Result<bool, DbError> {
    let clean = alias.to_lowercase().trim().to_string();
    sqlx::query("INSERT IGNORE INTO monitor_servers (alias) VALUES (?)")
        .bind(clean)
        .execute(pool)
        .await?;
    Ok(true)
}

pub async fn remove_monitor_server(pool: &MySqlPool, alias: &str) -> Result<bool, DbError> {
    let clean = alias.to_lowercase().trim().to_string();
    let res = sqlx::query("DELETE FROM monitor_servers WHERE alias = ?")
        .bind(clean)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

/// Hapus referensi alias dari monitoring dan konfigurasi maintenance.
pub async fn cleanup_alias_references(pool: &MySqlPool, alias: &str) -> Result<(), DbError> {
    let alias = alias.trim().to_lowercase();
    let _ = remove_monitor_server(pool, &alias).await;

    if let Some(cfg) = crate::repo::maintenance::get_config(pool).await? {
        let current: Vec<String> = serde_json::from_str(&cfg.selected_aliases).unwrap_or_default();
        let kept: Vec<String> = current
            .iter()
            .filter(|a| !a.eq_ignore_ascii_case(&alias))
            .cloned()
            .collect();
        if kept.len() != current.len() {
            let enabled = cfg.enabled == 1 && !kept.is_empty();
            let json_list = serde_json::to_string(&kept).unwrap_or_else(|_| "[]".to_string());
            crate::repo::maintenance::save_config(pool, enabled, &json_list, cfg.interval_days)
                .await?;
        }
    }

    Ok(())
}

/// Hapus alias beserta jejaknya: status monitor dan pilihan alias di konfigurasi maintenance.
pub async fn remove_alias_cascade(pool: &MySqlPool, alias: &str) -> Result<bool, DbError> {
    cleanup_alias_references(pool, alias).await?;
    remove_alias(pool, alias).await
}
