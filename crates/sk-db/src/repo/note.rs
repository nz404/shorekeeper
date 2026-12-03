use crate::error::DbError;
use crate::models::Note;
use sqlx::MySqlPool;

pub async fn add_note(
    pool: &MySqlPool,
    user_id: i64,
    title: &str,
    content: &str,
    tag: &str,
) -> Result<i64, DbError> {
    let res = sqlx::query("INSERT INTO notes (user_id, title, content, tag) VALUES (?, ?, ?, ?)")
        .bind(user_id)
        .bind(title)
        .bind(content)
        .bind(tag)
        .execute(pool)
        .await?;

    Ok(res.last_insert_id() as i64)
}

pub async fn get_notes(
    pool: &MySqlPool,
    user_id: i64,
    tag: Option<&str>,
) -> Result<Vec<Note>, DbError> {
    let rows: Vec<Note> = if let Some(t) = tag {
        sqlx::query_as(
            "SELECT id, user_id, title, content, tag, created_at, updated_at FROM notes WHERE user_id = ? AND tag = ? ORDER BY updated_at DESC LIMIT 20"
        )
        .bind(user_id)
        .bind(t)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, user_id, title, content, tag, created_at, updated_at FROM notes WHERE user_id = ? ORDER BY updated_at DESC LIMIT 20"
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?
    };

    Ok(rows)
}

pub async fn get_note_by_id(
    pool: &MySqlPool,
    id: i32,
    user_id: i64,
) -> Result<Option<Note>, DbError> {
    let res: Option<Note> = sqlx::query_as(
        "SELECT id, user_id, title, content, tag, created_at, updated_at FROM notes WHERE id = ? AND user_id = ?"
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    Ok(res)
}

pub async fn update_note(
    pool: &MySqlPool,
    id: i32,
    user_id: i64,
    title: &str,
    content: &str,
    tag: &str,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE notes SET title = ?, content = ?, tag = ? WHERE id = ? AND user_id = ?",
    )
    .bind(title)
    .bind(content)
    .bind(tag)
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn update_note_fields(
    pool: &MySqlPool,
    id: i32,
    user_id: i64,
    title: Option<&str>,
    content: Option<&str>,
    tag: Option<&str>,
) -> Result<bool, DbError> {
    let mut sets = Vec::new();
    if title.is_some() {
        sets.push("title = ?");
    }
    if content.is_some() {
        sets.push("content = ?");
    }
    if tag.is_some() {
        sets.push("tag = ?");
    }

    if sets.is_empty() {
        return Ok(false);
    }

    let sql = format!(
        "UPDATE notes SET {} WHERE id = ? AND user_id = ?",
        sets.join(", ")
    );
    let mut query = sqlx::query(&sql);
    if let Some(t) = title {
        query = query.bind(t);
    }
    if let Some(c) = content {
        query = query.bind(c);
    }
    if let Some(tg) = tag {
        query = query.bind(tg);
    }
    query = query.bind(id).bind(user_id);

    let res = query.execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn search_notes(
    pool: &MySqlPool,
    user_id: i64,
    keyword: &str,
) -> Result<Vec<Note>, DbError> {
    let pattern = format!("%{keyword}%");
    let rows: Vec<Note> = sqlx::query_as(
        "SELECT id, user_id, title, content, tag, created_at, updated_at FROM notes WHERE user_id = ? AND (title LIKE ? OR content LIKE ?) ORDER BY updated_at DESC LIMIT 10"
    )
    .bind(user_id)
    .bind(&pattern)
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn delete_note(pool: &MySqlPool, id: i32, user_id: i64) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM notes WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}
