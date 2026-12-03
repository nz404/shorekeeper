use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::util::{admin_user_id, fail, str_field};
use crate::state::WebState;

#[derive(Debug, Deserialize)]
pub struct NotesQuery {
    pub tag: Option<String>,
    pub q: Option<String>,
}

pub async fn list_notes_handler(
    State(state): State<WebState>,
    Query(q): Query<NotesQuery>,
) -> Response {
    let uid = admin_user_id(&state);
    let result = match q.q.as_deref().filter(|s| !s.trim().is_empty()) {
        Some(keyword) => sk_db::repo::note::search_notes(&state.pool, uid, keyword).await,
        None => {
            sk_db::repo::note::get_notes(
                &state.pool,
                uid,
                q.tag.as_deref().filter(|s| !s.is_empty()),
            )
            .await
        }
    };
    match result {
        Ok(notes) => Json(json!({ "ok": true, "notes": notes })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn get_note_handler(State(state): State<WebState>, Path(id): Path<i32>) -> Response {
    match sk_db::repo::note::get_note_by_id(&state.pool, id, admin_user_id(&state)).await {
        Ok(Some(note)) => Json(json!({ "ok": true, "note": note })).into_response(),
        Ok(None) => fail(StatusCode::NOT_FOUND, "Catatan tidak ditemukan."),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn add_note_handler(State(state): State<WebState>, Json(body): Json<Value>) -> Response {
    let title = str_field(&body, "title").trim().to_string();
    let content = str_field(&body, "content");
    let tag = body
        .get("tag")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("general")
        .to_string();

    if title.is_empty() || content.trim().is_empty() {
        return fail(StatusCode::BAD_REQUEST, "title dan content wajib diisi.");
    }
    if title.len() > 200 || tag.len() > 50 {
        return fail(
            StatusCode::BAD_REQUEST,
            "Judul (maks 200) atau tag (maks 50) terlalu panjang.",
        );
    }

    match sk_db::repo::note::add_note(&state.pool, admin_user_id(&state), &title, &content, &tag)
        .await
    {
        Ok(id) => Json(json!({ "ok": true, "id": id })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn update_note_handler(
    State(state): State<WebState>,
    Path(id): Path<i32>,
    Json(body): Json<Value>,
) -> Response {
    let pick = |key: &str| {
        body.get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .filter(|s| !s.trim().is_empty())
    };
    let (title, content, tag) = (pick("title"), pick("content"), pick("tag"));
    if title.is_none() && content.is_none() && tag.is_none() {
        return fail(StatusCode::BAD_REQUEST, "Tidak ada yang diubah.");
    }

    match sk_db::repo::note::update_note_fields(
        &state.pool,
        id,
        admin_user_id(&state),
        title.as_deref(),
        content.as_deref(),
        tag.as_deref(),
    )
    .await
    {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn delete_note_handler(State(state): State<WebState>, Path(id): Path<i32>) -> Response {
    match sk_db::repo::note::delete_note(&state.pool, id, admin_user_id(&state)).await {
        Ok(ok) => Json(json!({ "ok": ok })).into_response(),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}
