use crate::error::DbError;
use crate::models::ProxmoxCluster;
use sqlx::MySqlPool;

pub async fn get_all_clusters(pool: &MySqlPool) -> Result<Vec<ProxmoxCluster>, DbError> {
    let rows: Vec<ProxmoxCluster> = sqlx::query_as(
        "SELECT id, name, host, port, user, token_id, secret, token_secret, created_at FROM proxmox_clusters ORDER BY id ASC"
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_cluster_by_id(
    pool: &MySqlPool,
    id: i32,
) -> Result<Option<ProxmoxCluster>, DbError> {
    let res: Option<ProxmoxCluster> = sqlx::query_as(
        "SELECT id, name, host, port, user, token_id, secret, token_secret, created_at FROM proxmox_clusters WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub async fn add_cluster(
    pool: &MySqlPool,
    name: &str,
    host: &str,
    port: i32,
    user: &str,
    secret: &str,
) -> Result<i32, DbError> {
    let res = sqlx::query(
        "INSERT INTO proxmox_clusters (name, host, port, user, token_id, secret, token_secret) VALUES (?, ?, ?, ?, 'shorekeeper', ?, ?)"
    )
    .bind(name)
    .bind(host)
    .bind(port)
    .bind(user)
    .bind(secret)
    .bind(secret)
    .execute(pool)
    .await?;

    Ok(res.last_insert_id() as i32)
}

pub async fn update_cluster(
    pool: &MySqlPool,
    id: i32,
    name: &str,
    host: &str,
    port: i32,
    user: &str,
    secret: &str,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE proxmox_clusters SET name=?, host=?, port=?, user=?, token_id='shorekeeper', secret=?, token_secret=? WHERE id=?"
    )
    .bind(name)
    .bind(host)
    .bind(port)
    .bind(user)
    .bind(secret)
    .bind(secret)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn remove_cluster(pool: &MySqlPool, id: i32) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM proxmox_clusters WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}
