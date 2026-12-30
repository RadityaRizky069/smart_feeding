use crate::app::AppState;
use aquasense_shared::DevicesResponse;
use axum::{extract::State, Json};

pub async fn list_devices(State(state): State<AppState>) -> Json<DevicesResponse> {
    Json(DevicesResponse {
        devices: vec![state.device().await],
        channel_id: state.config.thingspeak.channel_id,
        poll_interval_secs: state.config.thingspeak.poll_interval_secs,
    })
}
