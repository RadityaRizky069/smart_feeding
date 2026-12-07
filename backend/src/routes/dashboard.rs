use crate::app::AppState;
use crate::error::AppResult;
use crate::models::NotificationRow;
use aquasense_shared::{DashboardResponse, HealthResponse, NotificationItem};
use axum::{extract::State, Json};
use chrono::Utc;

pub async fn health(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    let device = crate::models::get_primary_device(&state.pool).await?;
    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        mode: device.mode,
        database: "sqlite_connected".to_string(),
        server_time: Utc::now(),
    }))
}

pub async fn get_dashboard(State(state): State<AppState>) -> AppResult<Json<DashboardResponse>> {
    let device = crate::models::get_primary_device(&state.pool).await?;
    let settings = crate::models::get_settings(&state.pool).await?;
    let latest_sensor = crate::models::get_latest_sensor(&state.pool, &device.id).await?;
    let feeding = state.feeding.status(&state.pool).await?;
    let water_change = state.water_change.snapshot(&state.pool).await?;

    let (unread_notifications,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM notifications WHERE is_read = 0")
            .fetch_one(&state.pool)
            .await?;

    let notif_rows: Vec<NotificationRow> =
        sqlx::query_as("SELECT * FROM notifications ORDER BY created_at DESC LIMIT 6")
            .fetch_all(&state.pool)
            .await?;
    let recent_notifications: Vec<NotificationItem> =
        notif_rows.into_iter().map(Into::into).collect();

    Ok(Json(DashboardResponse {
        device,
        settings,
        latest_sensor,
        feeding,
        water_change,
        unread_notifications,
        recent_notifications,
        server_time: Utc::now(),
    }))
}
