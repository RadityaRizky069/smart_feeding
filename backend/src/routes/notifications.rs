use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use aquasense_shared::NotificationsResponse;
use axum::{
    extract::{Path, State},
    Json,
};

pub async fn list_notifications(
    State(state): State<AppState>,
) -> AppResult<Json<NotificationsResponse>> {
    let items = state.runtime.read().await.notifications.clone();
    let unread_count = items.iter().filter(|i| !i.is_read).count() as i64;

    Ok(Json(NotificationsResponse {
        unread_count,
        items,
    }))
}

pub async fn mark_read(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let mut rt = state.runtime.write().await;
    let item = rt
        .notifications
        .iter_mut()
        .find(|n| n.id == id)
        .ok_or_else(|| AppError::NotFound("Notifikasi tidak ditemukan.".into()))?;
    item.is_read = true;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn mark_all_read(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    for item in &mut state.runtime.write().await.notifications {
        item.is_read = true;
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}
