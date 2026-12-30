use crate::{app::AppState, error::AppError};
use aquasense_shared::{WaterChangeLiveStatus, WaterChangeSchedule, WaterChangeState};
use axum::{extract::State, Json};

const UNAVAILABLE: &str =
    "Channel ThingSpeak ini hanya mendukung sensor dan servo pakan. Pompa tidak tersedia.";

pub async fn snapshot(state: &AppState) -> WaterChangeLiveStatus {
    let level = state.display_sensor().await.map_or(0., |s| s.water_level);
    let prefs = state.prefs.read().await;
    let cfg = &prefs.settings;
    WaterChangeLiveStatus {
        auto_enabled: false,
        state: WaterChangeState::Idle,
        progress_percent: 0.,
        current_water_level: level,
        target_water_level: cfg.water_target_level,
        target_change_percent: cfg.water_change_percent,
        safety_min_level: cfg.water_safety_min,
        safety_max_level: cfg.water_safety_max,
        drain_pump_active: false,
        fill_pump_active: false,
        is_simulated: false,
        active_command_id: None,
        status_message: UNAVAILABLE.into(),
        last_water_change: None,
        next_schedule: None,
        recent_logs: vec![],
    }
}
pub async fn status(State(state): State<AppState>) -> Json<WaterChangeLiveStatus> {
    Json(snapshot(&state).await)
}
pub async fn list_schedules() -> Json<Vec<WaterChangeSchedule>> {
    Json(vec![])
}
pub async fn unsupported() -> AppError {
    AppError::SafetyViolation(UNAVAILABLE.into())
}
