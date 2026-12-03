use crate::error::DbError;
use crate::models::{TelegramAuthorizedUser, TelegramGroup};
use sqlx::MySqlPool;

pub async fn is_user_authorized(pool: &MySqlPool, user_id: &str) -> Result<bool, DbError> {
    let row: Option<(i32,)> =
        sqlx::query_as("SELECT 1 FROM telegram_authorized_users WHERE user_id = ? LIMIT 1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;

    Ok(row.is_some())
}

pub async fn add_authorized_user(
    pool: &MySqlPool,
    user_id: &str,
    added_by: &str,
) -> Result<(), DbError> {
    sqlx::query(
        r#"INSERT INTO telegram_authorized_users (user_id, added_by) VALUES (?, ?)
         ON DUPLICATE KEY UPDATE added_by = VALUES(added_by)"#,
    )
    .bind(user_id)
    .bind(added_by)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_authorized_user(
    pool: &MySqlPool,
    current_user_id: &str,
    next_user_id: &str,
    updated_by: &str,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE telegram_authorized_users SET user_id = ?, added_by = ? WHERE user_id = ?",
    )
    .bind(next_user_id)
    .bind(updated_by)
    .bind(current_user_id)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn remove_authorized_user(pool: &MySqlPool, user_id: &str) -> Result<(), DbError> {
    sqlx::query("DELETE FROM telegram_authorized_users WHERE user_id = ?")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_authorized_users(
    pool: &MySqlPool,
) -> Result<Vec<TelegramAuthorizedUser>, DbError> {
    let rows: Vec<TelegramAuthorizedUser> = sqlx::query_as(
        "SELECT user_id, added_by, created_at FROM telegram_authorized_users ORDER BY created_at ASC"
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn import_legacy_users(pool: &MySqlPool, user_ids: &[String]) -> Result<(), DbError> {
    let migration_key = "telegram_allowed_users_imported";
    let existing: Option<(String,)> =
        sqlx::query_as("SELECT value FROM settings WHERE `key` = ? LIMIT 1")
            .bind(migration_key)
            .fetch_optional(pool)
            .await?;

    if existing.is_some() {
        return Ok(());
    }

    for user_id in user_ids {
        let _ = sqlx::query(
            "INSERT IGNORE INTO telegram_authorized_users (user_id, added_by) VALUES (?, 'env-migration')"
        )
        .bind(user_id)
        .execute(pool)
        .await;
    }

    let _ = sqlx::query(
        "INSERT INTO settings (`key`, value) VALUES (?, '1') ON DUPLICATE KEY UPDATE value = VALUES(value)"
    )
    .bind(migration_key)
    .execute(pool)
    .await;

    Ok(())
}

pub async fn save_group(
    pool: &MySqlPool,
    chat_id: &str,
    title: &str,
    chat_type: &str,
    active: bool,
) -> Result<(), DbError> {
    sqlx::query(
        r#"INSERT INTO telegram_groups (chat_id, title, chat_type, active) VALUES (?, ?, ?, ?)
         ON DUPLICATE KEY UPDATE title = VALUES(title), chat_type = VALUES(chat_type), active = VALUES(active)"#
    )
    .bind(chat_id)
    .bind(if title.is_empty() { chat_id } else { title })
    .bind(chat_type)
    .bind(if active { 1 } else { 0 })
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_groups(pool: &MySqlPool) -> Result<Vec<TelegramGroup>, DbError> {
    let rows: Vec<TelegramGroup> = sqlx::query_as(
        "SELECT chat_id, title, chat_type, active, updated_at FROM telegram_groups ORDER BY title ASC"
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn set_alert_subscription(
    pool: &MySqlPool,
    chat_id: &str,
    enabled: bool,
) -> Result<(), DbError> {
    sqlx::query(
        r#"INSERT INTO alert_subscribers (chat_id, enabled) VALUES (?, ?)
         ON DUPLICATE KEY UPDATE enabled = VALUES(enabled)"#,
    )
    .bind(chat_id)
    .bind(if enabled { 1 } else { 0 })
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn ensure_alert_subscription(pool: &MySqlPool, chat_id: &str) -> Result<(), DbError> {
    sqlx::query("INSERT IGNORE INTO alert_subscribers (chat_id, enabled) VALUES (?, 1)")
        .bind(chat_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_alert_subscribers_raw(pool: &MySqlPool) -> Result<Vec<(String, i8)>, DbError> {
    let rows: Vec<(String, i8)> = sqlx::query_as("SELECT chat_id, enabled FROM alert_subscribers")
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

pub async fn set_report_subscription(
    pool: &MySqlPool,
    chat_id: &str,
    enabled: bool,
) -> Result<(), DbError> {
    sqlx::query(
        r#"INSERT INTO report_subscribers (chat_id, enabled) VALUES (?, ?)
         ON DUPLICATE KEY UPDATE enabled = VALUES(enabled)"#,
    )
    .bind(chat_id)
    .bind(if enabled { 1 } else { 0 })
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_report_subscribers_raw(pool: &MySqlPool) -> Result<Vec<(String, i8)>, DbError> {
    let rows: Vec<(String, i8)> = sqlx::query_as("SELECT chat_id, enabled FROM report_subscribers")
        .fetch_all(pool)
        .await?;

    Ok(rows)
}
