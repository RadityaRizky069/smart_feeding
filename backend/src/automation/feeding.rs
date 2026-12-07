use crate::automation::safety::{validate_feeding_command, FeedingSafetyInput};
use crate::database::DEFAULT_DEVICE_ID;
use crate::device::DeviceAdapter;
use crate::error::{AppError, AppResult};
use crate::models::{FeedingLogRow, FeedingScheduleRow};
use crate::services::notification::NotificationService;
use crate::simulator::SimulatorAdapter;
use crate::websocket::WsHub;
use aquasense_shared::{
    CommandResponse, FeedingLog, FeedingRunState, FeedingSchedule, FeedingStatusResponse,
    WaterChangeState, WsEvent,
};
use chrono::{DateTime, Duration, Utc};
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Default)]
struct FeedingRuntime {
    state: FeedingRunState,
    recent_command_ids: HashSet<String>,
    last_feed_at: Option<DateTime<Utc>>,
}

#[derive(Clone)]
pub struct FeedingController {
    runtime: Arc<RwLock<FeedingRuntime>>,
}

impl FeedingController {
    pub fn new() -> Self {
        Self {
            runtime: Arc::new(RwLock::new(FeedingRuntime::default())),
        }
    }

    pub async fn current_state(&self) -> FeedingRunState {
        self.runtime.read().await.state
    }

    pub async fn status(&self, pool: &SqlitePool) -> AppResult<FeedingStatusResponse> {
        let settings = crate::models::get_settings(pool).await?;
        let device = crate::models::get_primary_device(pool).await?;
        let rt = self.runtime.read().await;

        let today_start = Utc::now().format("%Y-%m-%dT00:00:00").to_string();
        let (today_count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM feeding_logs WHERE status = 'success' AND executed_at >= ?1",
        )
        .bind(&today_start)
        .fetch_one(pool)
        .await?;

        let recent_rows: Vec<FeedingLogRow> =
            sqlx::query_as("SELECT * FROM feeding_logs ORDER BY executed_at DESC LIMIT 20")
                .fetch_all(pool)
                .await?;
        let recent_logs: Vec<FeedingLog> = recent_rows.into_iter().map(Into::into).collect();
        let last_feeding = recent_logs.first().cloned();

        let sched_rows: Vec<FeedingScheduleRow> = sqlx::query_as(
            "SELECT * FROM feeding_schedules WHERE enabled = 1 ORDER BY time_hhmm ASC",
        )
        .fetch_all(pool)
        .await?;
        let schedules: Vec<FeedingSchedule> = sched_rows.into_iter().map(Into::into).collect();
        let next_schedule = find_next_feeding_schedule(&schedules);

        let cooldown_remaining_secs = rt
            .last_feed_at
            .map(|last| {
                let elapsed = (Utc::now() - last).num_seconds();
                (settings.feeding_cooldown_secs as i64 - elapsed).max(0)
            })
            .unwrap_or(0);

        let is_simulated = device.mode == aquasense_shared::DeviceMode::Simulation;
        let feeder_device_status = if device.connection_status != "online" {
            "Offline".to_string()
        } else if rt.state == FeedingRunState::Feeding {
            if is_simulated {
                "Memberi Pakan (SIMULASI)".to_string()
            } else {
                "Memberi Pakan".to_string()
            }
        } else if is_simulated {
            "Siap (SIMULASI)".to_string()
        } else {
            "Siap".to_string()
        };

        Ok(FeedingStatusResponse {
            auto_enabled: settings.auto_feeding_enabled,
            run_state: rt.state,
            feeder_device_status,
            is_simulated,
            today_count,
            max_per_day: settings.max_feedings_per_day,
            cooldown_remaining_secs,
            last_feeding,
            next_schedule,
            recent_logs,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn trigger_feeding(
        &self,
        pool: &SqlitePool,
        adapter: Arc<dyn DeviceAdapter>,
        simulator: SimulatorAdapter,
        ws_hub: WsHub,
        notifications: NotificationService,
        water_change_state: WaterChangeState,
        command_id: String,
        portion_size: String,
        portion_grams: f64,
        source: &str,
    ) -> AppResult<CommandResponse> {
        let command_id = command_id.trim().to_string();
        if command_id.is_empty() {
            return Err(AppError::BadRequest(
                "command_id unik wajib disertakan untuk mencegah perintah ganda.".to_string(),
            ));
        }

        // Cek duplikasi di DB dan memori
        let existing_db: Option<(String,)> =
            sqlx::query_as("SELECT id FROM feeding_logs WHERE command_id = ?1")
                .bind(&command_id)
                .fetch_optional(pool)
                .await?;
        if existing_db.is_some() {
            return Err(AppError::Conflict(
                "Perintah pemberian pakan dengan ID ini sudah pernah diproses.".to_string(),
            ));
        }

        let settings = crate::models::get_settings(pool).await?;
        let health = adapter.health().await;

        let today_start = Utc::now().format("%Y-%m-%dT00:00:00").to_string();
        let (today_count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM feeding_logs WHERE status = 'success' AND executed_at >= ?1",
        )
        .bind(&today_start)
        .fetch_one(pool)
        .await?;

        {
            let mut rt = self.runtime.write().await;
            if rt.recent_command_ids.contains(&command_id) {
                return Err(AppError::Conflict(
                    "Perintah ganda terdeteksi dan diblokir.".to_string(),
                ));
            }

            let seconds_since_last_feed = rt
                .last_feed_at
                .map(|last| (Utc::now() - last).num_seconds());

            validate_feeding_command(&FeedingSafetyInput {
                device_online: health.online,
                feeder_ready: health.feeder_ready,
                current_feeding_state: rt.state,
                water_change_state,
                today_count,
                max_per_day: settings.max_feedings_per_day,
                seconds_since_last_feed,
                cooldown_secs: settings.feeding_cooldown_secs,
                portion_grams,
            })
            .map_err(AppError::SafetyViolation)?;

            rt.recent_command_ids.insert(command_id.clone());
            rt.state = FeedingRunState::Feeding;
        }

        let is_simulated = adapter.mode() == aquasense_shared::DeviceMode::Simulation;
        let start_msg = if is_simulated {
            format!(
                "SIMULASI: Mengeluarkan pakan {} ({:.1} g)...",
                portion_size, portion_grams
            )
        } else {
            format!(
                "Mengirim perintah pakan {} ({:.1} g) ke perangkat...",
                portion_size, portion_grams
            )
        };

        ws_hub.broadcast(WsEvent::FeedingStatus {
            run_state: FeedingRunState::Feeding,
            is_simulated,
            message: start_msg,
            today_count,
            last_feeding: None,
        });

        let ack_res = adapter.execute_feeding(&command_id, portion_grams).await;
        let now = Utc::now();

        match ack_res {
            Ok(ack) => {
                // Jalankan durasi animasi feeder secara asinkron lalu selesaikan dan catat ke DB
                let controller = self.clone();
                let pool_bg = pool.clone();
                let ws_bg = ws_hub.clone();
                let notif_bg = notifications.clone();
                let sim_bg = simulator.clone();
                let cmd_bg = command_id.clone();
                let p_size = portion_size.clone();
                let src = source.to_string();

                tokio::spawn(async move {
                    // Simulasi durasi mekanisme servo feeder (3.5 detik) agar animasi terlihat halus
                    tokio::time::sleep(std::time::Duration::from_millis(3500)).await;
                    if ack.is_simulated {
                        sim_bg.set_feeding_active(false).await;
                    }

                    let exec_time = Utc::now();
                    let log = FeedingLog {
                        id: Uuid::new_v4().to_string(),
                        command_id: cmd_bg.clone(),
                        device_id: DEFAULT_DEVICE_ID.to_string(),
                        portion_size: p_size.clone(),
                        portion_grams,
                        status: "success".to_string(),
                        source: src.clone(),
                        is_simulated: ack.is_simulated,
                        error_message: None,
                        executed_at: exec_time,
                    };

                    let _ = sqlx::query(
                        r#"
                        INSERT INTO feeding_logs (
                            id, command_id, device_id, portion_size, portion_grams,
                            status, source, is_simulated, error_message, executed_at
                        )
                        VALUES (?1, ?2, ?3, ?4, ?5, 'success', ?6, ?7, NULL, ?8)
                        "#,
                    )
                    .bind(&log.id)
                    .bind(&log.command_id)
                    .bind(&log.device_id)
                    .bind(&log.portion_size)
                    .bind(log.portion_grams)
                    .bind(&log.source)
                    .bind(if log.is_simulated { 1 } else { 0 })
                    .bind(exec_time.to_rfc3339())
                    .execute(&pool_bg)
                    .await;

                    {
                        let mut rt = controller.runtime.write().await;
                        rt.state = FeedingRunState::Completed;
                        rt.last_feed_at = Some(exec_time);
                    }

                    let sim_badge = if ack.is_simulated { " (SIMULASI)" } else { "" };
                    let title = format!("Pemberian Pakan Berhasil{}", sim_badge);
                    let detail = format!(
                        "Porsi {} ({:.1} g) selesai melalui kontrol {}.",
                        p_size, portion_grams, src
                    );

                    let _ = notif_bg
                        .record_activity(
                            &pool_bg,
                            DEFAULT_DEVICE_ID,
                            "feeding",
                            "success",
                            &title,
                            &detail,
                            ack.is_simulated,
                        )
                        .await;
                    let _ = notif_bg
                        .create_notification(
                            &pool_bg,
                            &ws_bg,
                            DEFAULT_DEVICE_ID,
                            "info",
                            "feeding",
                            &title,
                            &detail,
                        )
                        .await;

                    ws_bg.broadcast(WsEvent::FeedingStatus {
                        run_state: FeedingRunState::Completed,
                        is_simulated: ack.is_simulated,
                        message: detail,
                        today_count: today_count + 1,
                        last_feeding: Some(log),
                    });

                    // Kembali ke IDLE setelah 3 detik
                    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                    let mut rt = controller.runtime.write().await;
                    if rt.state == FeedingRunState::Completed {
                        rt.state = FeedingRunState::Idle;
                    }
                });

                Ok(CommandResponse {
                    ok: true,
                    command_id,
                    message: ack.message,
                    is_simulated: ack.is_simulated,
                })
            }
            Err(err) => {
                {
                    let mut rt = self.runtime.write().await;
                    rt.state = FeedingRunState::Failed;
                }
                let err_msg = err.to_string();
                let _ = sqlx::query(
                    r#"
                    INSERT INTO feeding_logs (
                        id, command_id, device_id, portion_size, portion_grams,
                        status, source, is_simulated, error_message, executed_at
                    )
                    VALUES (?1, ?2, ?3, ?4, ?5, 'failed', ?6, ?7, ?8, ?9)
                    "#,
                )
                .bind(Uuid::new_v4().to_string())
                .bind(&command_id)
                .bind(DEFAULT_DEVICE_ID)
                .bind(&portion_size)
                .bind(portion_grams)
                .bind(source)
                .bind(if is_simulated { 1 } else { 0 })
                .bind(&err_msg)
                .bind(now.to_rfc3339())
                .execute(pool)
                .await;

                let _ = notifications
                    .record_activity(
                        pool,
                        DEFAULT_DEVICE_ID,
                        "feeding",
                        "failed",
                        "Pemberian Pakan Gagal",
                        &err_msg,
                        is_simulated,
                    )
                    .await;
                let _ = notifications
                    .create_notification(
                        pool,
                        &ws_hub,
                        DEFAULT_DEVICE_ID,
                        "critical",
                        "feeding",
                        "Pemberian Pakan Gagal",
                        &err_msg,
                    )
                    .await;

                ws_hub.broadcast(WsEvent::FeedingStatus {
                    run_state: FeedingRunState::Failed,
                    is_simulated,
                    message: err_msg.clone(),
                    today_count,
                    last_feeding: None,
                });

                // Reset state ke IDLE setelah gagal
                let controller = self.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                    let mut rt = controller.runtime.write().await;
                    if rt.state == FeedingRunState::Failed {
                        rt.state = FeedingRunState::Idle;
                    }
                });

                Err(AppError::Internal(err_msg))
            }
        }
    }
}

pub fn find_next_feeding_schedule(schedules: &[FeedingSchedule]) -> Option<FeedingSchedule> {
    if schedules.is_empty() {
        return None;
    }
    // Gunakan waktu lokal WIB (+7 default) untuk memilih jadwal terdekat berikutnya
    let now_local = Utc::now() + Duration::hours(7);
    let current_hhmm = now_local.format("%H:%M").to_string();
    schedules
        .iter()
        .find(|s| s.enabled && s.time_hhmm > current_hhmm)
        .cloned()
        .or_else(|| schedules.iter().find(|s| s.enabled).cloned())
}
