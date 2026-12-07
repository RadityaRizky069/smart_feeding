use crate::automation::{feeding::FeedingController, water_change::WaterChangeController};
use crate::config::AppConfig;
use crate::device::DeviceAdapter;
use crate::mqtt::MqttDeviceAdapter;
use crate::routes::api_router;
use crate::services::notification::NotificationService;
use crate::simulator::SimulatorAdapter;
use crate::websocket::WsHub;
use aquasense_shared::DeviceMode;
use axum::Router;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub pool: SqlitePool,
    pub ws_hub: WsHub,
    pub simulator: SimulatorAdapter,
    pub mqtt: MqttDeviceAdapter,
    pub feeding: FeedingController,
    pub water_change: WaterChangeController,
    pub notifications: NotificationService,
}

impl AppState {
    pub fn new(config: AppConfig, pool: SqlitePool) -> Self {
        let mqtt = MqttDeviceAdapter::new(config.mqtt.clone());
        Self {
            config,
            pool,
            ws_hub: WsHub::new(),
            simulator: SimulatorAdapter::new(),
            mqtt,
            feeding: FeedingController::new(),
            water_change: WaterChangeController::new(),
            notifications: NotificationService::new(),
        }
    }

    /// Mengembalikan DeviceAdapter aktif berdasarkan mode perangkat di database.
    pub async fn active_adapter(&self) -> Arc<dyn DeviceAdapter> {
        let mode = crate::models::get_primary_device(&self.pool)
            .await
            .map(|d| d.mode)
            .unwrap_or(DeviceMode::Simulation);

        match mode {
            DeviceMode::Simulation => Arc::new(self.simulator.clone()),
            DeviceMode::Hardware => Arc::new(self.mqtt.clone()),
        }
    }
}

pub fn build_router(state: AppState) -> Router {
    let static_dir = PathBuf::from(&state.config.static_dir);
    let index_file = static_dir.join("index.html");

    let spa_service = ServeDir::new(&static_dir).fallback(ServeFile::new(index_file));

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    api_router()
        .fallback_service(spa_service)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
