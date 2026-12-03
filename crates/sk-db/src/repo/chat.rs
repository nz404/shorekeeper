use crate::error::DbError;
use crate::models::ChatHistoryEntry;
use sqlx::MySqlPool;

pub async fn save_chat(
    pool: &MySqlPool,
    user_id: i64,
    role: &str,
    message: &str,
) -> Result<(), DbError> {
    sqlx::query("INSERT INTO chat_history (user_id, role, message) VALUES (?, ?, ?)")
        .bind(user_id)
        .bind(role)
        .bind(message)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_chat_context(
    pool: &MySqlPool,
    user_id: i64,
) -> Result<Vec<ChatHistoryEntry>, DbError> {
    let mut rows: Vec<ChatHistoryEntry> = sqlx::query_as(
        "SELECT id, user_id, role, message, created_at FROM chat_history WHERE user_id = ? ORDER BY id DESC LIMIT 10"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    rows.reverse();
    Ok(rows)
}

pub async fn get_chat_by_date(
    pool: &MySqlPool,
    user_id: i64,
    date: &str,
) -> Result<Vec<ChatHistoryEntry>, DbError> {
    let rows: Vec<ChatHistoryEntry> = sqlx::query_as(
        "SELECT id, user_id, role, message, created_at FROM chat_history WHERE user_id = ? AND DATE(created_at) = ? ORDER BY created_at ASC"
    )
    .bind(user_id)
    .bind(date)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn clear_chat_history(pool: &MySqlPool, user_id: i64) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM chat_history WHERE user_id = ?")
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn get_all_chat_history(
    pool: &MySqlPool,
    user_id: i64,
) -> Result<Vec<ChatHistoryEntry>, DbError> {
    let rows: Vec<ChatHistoryEntry> = sqlx::query_as(
        "SELECT id, user_id, role, message, created_at FROM chat_history WHERE user_id = ? ORDER BY created_at ASC"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn import_chat_history(
    pool: &MySqlPool,
    user_id: i64,
    chats: &[serde_json::Value],
) -> Result<bool, DbError> {
    let mut tx = pool.begin().await?;
    for chat in chats {
        let role = chat.get("role").and_then(|v| v.as_str()).unwrap_or("user");
        let message = chat.get("message").and_then(|v| v.as_str()).unwrap_or("");
        let created_at = chat.get("created_at").and_then(|v| v.as_str());

        if let Some(ts) = created_at {
            sqlx::query(
                "INSERT INTO chat_history (user_id, role, message, created_at) VALUES (?, ?, ?, ?)",
            )
            .bind(user_id)
            .bind(role)
            .bind(message)
            .bind(ts)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query("INSERT INTO chat_history (user_id, role, message) VALUES (?, ?, ?)")
                .bind(user_id)
                .bind(role)
                .bind(message)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(true)
}
