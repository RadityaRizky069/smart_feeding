use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::models::NotificationRow;
use crate::services::auth::AuthUser;
use aquasense_shared::{NotificationItem, NotificationsResponse};
use axum::{
    extract::{Path, State},
    Json,
};

pub async fn list_notifications(
    State(state): State<AppState>,
) -> AppResult<Json<NotificationsResponse>> {
    let rows: Vec<NotificationRow> =
        sqlx::query_as("SELECT * FROM notifications ORDER BY created_at DESC LIMIT 80")
            .fetch_all(&state.pool)
            .await?;
    let items: Vec<NotificationItem> = rows.into_iter().map(Into::into).collect();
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
    let res = sqlx::query("UPDATE notifications SET is_read = 1 WHERE id = ?1")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Notifikasi tidak ditemukan.".to_string(),
        ));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn mark_all_read(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("UPDATE notifications SET is_read = 1 WHERE is_read = 0")
        .execute(&state.pool)
        .await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
