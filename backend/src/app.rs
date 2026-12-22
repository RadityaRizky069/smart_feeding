use crate::automation::{feeding::FeedingController, water_change::WaterChangeController};
use crate::config::AppConfig;
use crate::device::DeviceAdapter;
use crate::mqtt::device_sim::MqttDeviceSimulator;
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
use tokio::sync::Mutex;
use tower_http::compression::CompressionLayer;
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
    pub mqtt_device_sim: MqttDeviceSimulator,
    pub feeding: FeedingController,
    pub water_change: WaterChangeController,
    pub notifications: NotificationService,
    /// Menyerialkan validasi silang + start antara feeding dan water change
    /// sehingga tidak ada celah TOCTOU di antara keduanya.
    pub automation_gate: Arc<Mutex<()>>,
}

impl AppState {
    pub fn new(config: AppConfig, pool: SqlitePool) -> Self {
        let mqtt = MqttDeviceAdapter::new(config.mqtt.clone());
        let mqtt_device_sim = MqttDeviceSimulator::new(config.mqtt.clone());
        Self {
            config,
            pool,
            ws_hub: WsHub::new(),
            simulator: SimulatorAdapter::new(),
            mqtt,
            mqtt_device_sim,
            feeding: FeedingController::new(),
            water_change: WaterChangeController::new(),
            notifications: NotificationService::new(),
            automation_gate: Arc::new(Mutex::new(())),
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
        .layer(CompressionLayer::new())
        .layer(axum::middleware::from_fn(cache_headers))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Cache statis berjenjang: bundle hashed (WASM/JS hasil Trunk) immutable,
/// CSS/JS aset publik harian, index.html selalu revalidasi.
async fn cache_headers(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let path = req.uri().path().to_owned();
    let mut resp = next.run(req).await;
    let value = if path.ends_with(".wasm") || path.contains("aquasense-frontend-") {
        Some("public, max-age=31536000, immutable")
    } else if path.starts_with("/styles/") || path.starts_with("/assets/") {
        Some("public, max-age=86400")
    } else if path == "/" || path.ends_with(".html") {
        Some("no-cache")
    } else {
        None
    };
    if let Some(v) = value {
        if let Ok(hv) = axum::http::HeaderValue::from_str(v) {
            resp.headers_mut()
                .insert(axum::http::header::CACHE_CONTROL, hv);
        }
    }
    resp
}
