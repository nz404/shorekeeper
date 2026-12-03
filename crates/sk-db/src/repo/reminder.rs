use crate::error::DbError;
use crate::models::Reminder;
use chrono::NaiveDateTime;
use sqlx::MySqlPool;

pub async fn add_reminder(
    pool: &MySqlPool,
    user_id: i64,
    message: &str,
    remind_at: NaiveDateTime,
    repeat_type: &str,
) -> Result<i64, DbError> {
    let res = sqlx::query(
        "INSERT INTO reminders (user_id, message, remind_at, repeat_type) VALUES (?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(message)
    .bind(remind_at)
    .bind(repeat_type)
    .execute(pool)
    .await?;

    Ok(res.last_insert_id() as i64)
}

/// `now_local` harus waktu lokal (zona TIMEZONE aplikasi), BUKAN NOW() milik DB:
/// `remind_at` disimpan sebagai waktu lokal hasil parse, sedangkan NOW() mengikuti zona sesi
/// DB (umumnya UTC) sehingga pengingat terlambat beberapa jam (7 jam untuk Asia/Jakarta).
pub async fn get_due_reminders(
    pool: &MySqlPool,
    now_local: NaiveDateTime,
) -> Result<Vec<Reminder>, DbError> {
    let rows: Vec<Reminder> = sqlx::query_as(
        "SELECT id, user_id, message, remind_at, repeat_type, active, created_at FROM reminders WHERE active = 1 AND remind_at <= ?"
    )
    .bind(now_local)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn update_reminder_time(
    pool: &MySqlPool,
    id: i32,
    next_at: NaiveDateTime,
) -> Result<(), DbError> {
    sqlx::query("UPDATE reminders SET remind_at = ? WHERE id = ?")
        .bind(next_at)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn deactivate_reminder(pool: &MySqlPool, id: i32) -> Result<(), DbError> {
    sqlx::query("UPDATE reminders SET active = 0 WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_active_reminders(
    pool: &MySqlPool,
    user_id: i64,
) -> Result<Vec<Reminder>, DbError> {
    let rows: Vec<Reminder> = sqlx::query_as(
        "SELECT id, user_id, message, remind_at, repeat_type, active, created_at FROM reminders WHERE user_id = ? AND active = 1 ORDER BY remind_at ASC"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn delete_reminder(pool: &MySqlPool, id: i32, user_id: i64) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM reminders WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn update_reminder_message(
    pool: &MySqlPool,
    id: i32,
    user_id: i64,
    message: &str,
) -> Result<bool, DbError> {
    let res =
        sqlx::query("UPDATE reminders SET message = ? WHERE id = ? AND user_id = ? AND active = 1")
            .bind(message)
            .bind(id)
            .bind(user_id)
            .execute(pool)
            .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn update_reminder_full(
    pool: &MySqlPool,
    id: i32,
    user_id: i64,
    message: Option<&str>,
    remind_at: Option<NaiveDateTime>,
    repeat_type: Option<&str>,
) -> Result<bool, DbError> {
    let mut q = String::from("UPDATE reminders SET ");
    let mut sets = Vec::new();

    if message.is_some() {
        sets.push("message = ?");
    }
    if remind_at.is_some() {
        sets.push("remind_at = ?");
    }
    if repeat_type.is_some() {
        sets.push("repeat_type = ?");
    }

    if sets.is_empty() {
        return Ok(false);
    }

    q.push_str(&sets.join(", "));
    q.push_str(" WHERE id = ? AND user_id = ?");

    let mut query = sqlx::query(&q);
    if let Some(m) = message {
        query = query.bind(m);
    }
    if let Some(r) = remind_at {
        query = query.bind(r);
    }
    if let Some(rt) = repeat_type {
        query = query.bind(rt);
    }

    query = query.bind(id).bind(user_id);
    let res = query.execute(pool).await?;

    Ok(res.rows_affected() > 0)
}
