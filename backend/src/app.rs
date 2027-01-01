use crate::{
    config::AppConfig,
    device::{thingspeak::ThingSpeakAdapter, DeviceAdapter},
    local_db::{LocalDb, FILE},
    models::{ConfigFile, Runtime},
    routes::api_router,
    websocket::WsHub,
    DEFAULT_DEVICE_ID,
};
use aquasense_shared::{DeviceInfo, DeviceMode};
use axum::Router;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub local: Option<LocalDb>,
    pub config: AppConfig,
    pub prefs: Arc<ConfigFile>,
    pub runtime: Arc<RwLock<Runtime>>,
    pub ws_hub: WsHub,
    pub thingspeak: ThingSpeakAdapter,
    pub automation_gate: Arc<Mutex<()>>,
    pub history: Arc<crate::routes::sensors::HistoryCache>,
    pub summary: Arc<crate::routes::sensors::SummaryCache>,
}

impl AppState {
    pub async fn new(config: AppConfig) -> anyhow::Result<Self> {
        let path = format!("data/preferences-{}.json", config.thingspeak.channel_id);
        let local = match LocalDb::open(FILE, config.thingspeak.channel_id).await {
            Ok(db) => Some(db),
            Err(e) => {
                tracing::error!(%e, "SQLite tidak tersedia, tetap membaca ThingSpeak");
                None
            }
        };
        Self::with_preferences(config, path, local).await
    }

    pub async fn with_preferences(
        config: AppConfig,
        path: impl AsRef<std::path::Path>,
        local: Option<LocalDb>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            local,
            thingspeak: ThingSpeakAdapter::new(config.thingspeak.clone()),
            config,
            prefs: Arc::new(ConfigFile::load(path).await?),
            runtime: Arc::default(),
            ws_hub: WsHub::new(),
            automation_gate: Arc::default(),
            history: Arc::default(),
            summary: Arc::default(),
        })
    }

    // Never send stored readings back into DeviceAdapter::observe. Health,
    // alerts and the feeder must depend exclusively on actual cloud polling.
    pub async fn display_sensor(&self) -> Option<aquasense_shared::SensorReading> {
        if let Some(sample) = self.thingspeak.latest().await {
            return Some(sample);
        }
        self.local
            .as_ref()?
            .readings(chrono::DateTime::UNIX_EPOCH, 1)
            .await
            .ok()?
            .pop()
    }

    pub async fn archive(&self, readings: &[aquasense_shared::SensorReading]) {
        if let Some(db) = &self.local {
            if let Err(e) = db.save(readings, None).await {
                tracing::warn!(%e, "Gagal menyimpan pembacaan ke SQLite");
            }
        }
    }

    pub async fn device(&self) -> DeviceInfo {
        let health = self.thingspeak.health().await;
        let last_seen = if health.last_seen == chrono::DateTime::UNIX_EPOCH {
            self.display_sensor()
                .await
                .map_or(health.last_seen, |s| s.recorded_at)
        } else {
            health.last_seen
        };
        DeviceInfo {
            id: DEFAULT_DEVICE_ID.into(),
            name: format!("ThingSpeak · {}", self.config.thingspeak.channel_id),
            device_type: "ESP32".into(),
            mode: DeviceMode::ThingSpeak,
            connection_status: if health.online { "online" } else { "offline" }.into(),
            last_seen,
            firmware_version: None,
            has_turbidity_sensor: true,
            has_do_sensor: false,
            has_leak_sensor: false,
            has_feeder_actuator: true,
            has_drain_pump: false,
            has_fill_pump: false,
            mqtt_status: "disabled".into(),
            mqtt_verified: false,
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
