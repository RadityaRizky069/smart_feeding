pub mod aquascape;
pub mod auth;
pub mod dashboard;
pub mod devices;
pub mod feeding;
pub mod logs;
pub mod notifications;
pub mod sensors;
pub mod settings;
pub mod water_change;

use crate::app::AppState;
use crate::websocket::ws_handler;
use axum::{
    routing::{delete, get, post, put},
    Router,
};

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(dashboard::health))
        .route("/api/auth/status", get(auth::status))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/demo", post(auth::demo_login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/dashboard", get(dashboard::get_dashboard))
        .route("/api/sensors/latest", get(sensors::latest))
        .route("/api/sensors/history", get(sensors::history))
        .route("/api/devices", get(devices::list_devices))
        .route("/api/devices/mqtt/test", post(devices::test_mqtt))
        .route(
            "/api/devices/mqtt/simulator",
            get(devices::mqtt_simulator_status),
        )
        .route(
            "/api/devices/mqtt/simulator",
            post(devices::set_mqtt_simulator),
        )
        .route("/api/devices/mode", post(devices::switch_mode))
        .route("/api/simulator/reset", post(devices::reset_simulator))
        .route("/api/feeding/status", get(feeding::status))
        .route("/api/feeding/schedules", get(feeding::list_schedules))
        .route("/api/feeding/schedules", post(feeding::create_schedule))
        .route("/api/feeding/schedules/{id}", put(feeding::update_schedule))
        .route(
            "/api/feeding/schedules/{id}",
            delete(feeding::delete_schedule),
        )
        .route("/api/feeding/manual", post(feeding::manual_feed))
        .route("/api/feeding/toggle", post(feeding::toggle_auto))
        .route("/api/water-change/status", get(water_change::status))
        .route(
            "/api/water-change/schedules",
            get(water_change::list_schedules),
        )
        .route(
            "/api/water-change/schedules",
            post(water_change::create_schedule),
        )
        .route(
            "/api/water-change/schedules/{id}",
            put(water_change::update_schedule),
        )
        .route(
            "/api/water-change/schedules/{id}",
            delete(water_change::delete_schedule),
        )
        .route("/api/water-change/start", post(water_change::start))
        .route("/api/water-change/stop", post(water_change::stop))
        .route("/api/water-change/toggle", post(water_change::toggle_auto))
        .route("/api/logs", get(logs::list_logs))
        .route("/api/notifications", get(notifications::list_notifications))
        .route(
            "/api/notifications/read-all",
            put(notifications::mark_all_read),
        )
        .route(
            "/api/notifications/{id}/read",
            put(notifications::mark_read),
        )
        .route("/api/settings", get(settings::get_settings))
        .route("/api/settings", put(settings::update_settings))
        .route("/api/aquascape", get(aquascape::get_layout))
        .route("/api/aquascape", put(aquascape::save_layout))
        .route("/ws", get(ws_handler))
}
