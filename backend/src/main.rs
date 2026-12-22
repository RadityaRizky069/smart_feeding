mod app;
mod automation;
mod config;
mod database;
mod device;
mod error;
mod models;
mod mqtt;
mod routes;
mod services;
mod simulator;
mod websocket;

use crate::app::{build_router, AppState};
use crate::automation::scheduler::spawn_background_loops;
use crate::config::AppConfig;
use crate::database::{init_pool, seed_demo_data};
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
    tracing::info!(
        host = %config.host,
        port = config.port,
        mode = ?config.initial_mode,
        "Memulai AquaSense Smart Aquarium IoT Server"
    );

    let pool = init_pool(&config).await?;
    seed_demo_data(&pool, &config).await?;

    let state = AppState::new(config.clone(), pool);
    spawn_background_loops(state.clone());

    let app = build_router(state);
    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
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

#[cfg(test)]
mod integration_tests {
    use crate::automation::safety::check_settings_consistency;
    use crate::config::AppConfig;
    use crate::database::{init_pool, run_migrations, seed_demo_data};
    use crate::device::DeviceAdapter;
    use crate::services::auth::{authenticate_user, validate_session_token};
    use crate::simulator::SimulatorAdapter;

    #[tokio::test]
    async fn database_migration_seed_and_auth_flow() {
        let mut cfg = AppConfig::from_env();
        cfg.database_url = "sqlite::memory:".to_string();
        let pool = init_pool(&cfg).await.expect("init memory db");
        seed_demo_data(&pool, &cfg).await.expect("seed demo data");

        let settings = crate::models::get_settings(&pool).await.expect("settings");
        assert!(check_settings_consistency(&settings));

        let login = authenticate_user(&pool, &cfg.demo_username, &cfg.demo_password, 24)
            .await
            .expect("login ok");
        let user = validate_session_token(&pool, &login.token)
            .await
            .expect("validate token")
            .expect("session active");
        assert_eq!(user.username, cfg.demo_username);
    }

    #[tokio::test]
    async fn migrasi_idempoten_untuk_kolom_simulator() {
        let mut cfg = AppConfig::from_env();
        cfg.database_url = "sqlite::memory:".to_string();

        // Sesi pertama: seed memakai nilai environment (false).
        let pool = init_pool(&cfg).await.expect("init memory db");
        seed_demo_data(&pool, &cfg).await.expect("seed");
        assert!(!crate::models::device_sim_enabled(&pool).await);

        // ALTER TABLE tidak idempoten — jalankan ulang tidak boleh gagal dan
        // tidak boleh menimpa pilihan yang sudah tersimpan.
        run_migrations(&pool, true)
            .await
            .expect("migrasi dijalankan ulang");
        assert!(!crate::models::device_sim_enabled(&pool).await);

        // Database baru dengan environment true ikut menyalakan simulator.
        let mut cfg_on = cfg.clone();
        cfg_on.mqtt.device_sim_enabled = true;
        let pool_on = init_pool(&cfg_on).await.expect("init memory db kedua");
        seed_demo_data(&pool_on, &cfg_on).await.expect("seed kedua");
        assert!(crate::models::device_sim_enabled(&pool_on).await);
    }

    #[tokio::test]
    async fn simulator_enforces_pump_mutual_exclusion() {
        let sim = SimulatorAdapter::new();
        sim.set_drain_pump("cmd-1", true).await.expect("drain on");
        let err = sim.set_fill_pump("cmd-2", true).await;
        assert!(
            err.is_err(),
            "fill pump must not start while drain pump is active"
        );

        sim.emergency_stop().await.expect("estop ok");
        let health = sim.health().await;
        assert!(!health.drain_pump_active);
        assert!(!health.fill_pump_active);
    }
}
