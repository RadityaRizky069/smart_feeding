mod analytics;
mod app;
mod automation;
mod config;
mod device;
mod error;
mod local_db;
mod models;
mod routes;
mod services;
mod websocket;

use crate::app::{build_router, AppState};
use crate::automation::scheduler::spawn_background_loops;
use crate::config::AppConfig;
pub const DEFAULT_DEVICE_ID: &str = "AQ-IOT-001";
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "aquasense_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();
    anyhow::ensure!(
        config.thingspeak.configured(),
        "Lengkapi THINGSPEAK_CHANNEL_ID dan THINGSPEAK_READ_API_KEY di .env"
    );
    if std::env::args().nth(1).as_deref() == Some("--sync-only") {
        let db = local_db::LocalDb::open(local_db::FILE, config.thingspeak.channel_id).await?;
        let adapter = device::thingspeak::ThingSpeakAdapter::new(config.thingspeak);
        let count = db.sync(&adapter).await?;
        db.close().await;
        println!("{count} pembacaan baru disimpan di {}", local_db::FILE);
        return Ok(());
    }
    let state = AppState::new(config.clone()).await?;

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    spawn_background_loops(state.clone());
    let app = build_router(state);
    tracing::info!("AquaSense berjalan di http://{}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("Menerima sinyal shutdown, menghentikan server AquaSense dengan aman...");
}
