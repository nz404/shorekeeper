use crate::error::DbError;
use sqlx::MySqlPool;

pub async fn get_setting(pool: &MySqlPool, key: &str) -> Result<Option<String>, DbError> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM settings WHERE `key` = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(|(val,)| val))
}

pub async fn set_setting(pool: &MySqlPool, key: &str, value: &str) -> Result<bool, DbError> {
    let res = sqlx::query(
        "INSERT INTO settings (`key`, value) VALUES (?, ?) ON DUPLICATE KEY UPDATE value = ?",
    )
    .bind(key)
    .bind(value)
    .bind(value)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn get_settings_batch(
    pool: &MySqlPool,
    keys: &[&str],
) -> Result<std::collections::HashMap<String, String>, DbError> {
    if keys.is_empty() {
        return Ok(std::collections::HashMap::new());
    }

    let placeholders = keys.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let query_str = format!("SELECT `key`, value FROM settings WHERE `key` IN ({placeholders})");

    let mut query = sqlx::query_as::<_, (String, String)>(&query_str);
    for k in keys {
        query = query.bind(*k);
    }

    let rows = query.fetch_all(pool).await?;
    let mut map = std::collections::HashMap::new();
    for (k, v) in rows {
        map.insert(k, v);
    }
    Ok(map)
}
