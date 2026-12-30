use crate::{app::AppState, routes::water_change};
use aquasense_shared::{DashboardResponse, DeviceMode, HealthResponse};
use axum::{extract::State, Json};
use chrono::Utc;

pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        mode: DeviceMode::ThingSpeak,
        database: if state.local.is_some() {
            "thingspeak+sqlite"
        } else {
            "thingspeak"
        }
        .into(),
        server_time: Utc::now(),
    })
}

pub async fn get_dashboard(State(state): State<AppState>) -> Json<DashboardResponse> {
    let notifications = state.runtime.read().await.notifications.clone();
    let settings = state.prefs.read().await.settings.clone();
    Json(DashboardResponse {
        device: state.device().await,
        settings,
        latest_sensor: state.display_sensor().await,
        feeding: state.feeding_status().await,
        water_change: water_change::snapshot(&state).await,
        unread_notifications: notifications.iter().filter(|n| !n.is_read).count() as i64,
        recent_notifications: notifications.into_iter().take(6).collect(),
        server_time: Utc::now(),
    })
}
