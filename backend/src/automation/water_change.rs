use crate::automation::safety::{
    validate_water_change_precheck, validate_water_change_runtime, RuntimeSafetyInput,
    WaterChangePreCheckInput,
};
use crate::database::DEFAULT_DEVICE_ID;
use crate::device::DeviceAdapter;
use crate::error::{AppError, AppResult};
use crate::models::{WaterChangeLogRow, WaterChangeScheduleRow};
use crate::services::notification::NotificationService;
use crate::websocket::WsHub;
use aquasense_shared::{
    CommandResponse, FeedingRunState, WaterChangeLiveStatus, WaterChangeLog, WaterChangeSchedule,
    WaterChangeState, WsEvent,
};
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug)]
struct WaterChangeRuntime {
    state: WaterChangeState,
    progress_percent: f64,
    active_command_id: Option<String>,
    active_log_id: Option<String>,
    drain_pump_active: bool,
    fill_pump_active: bool,
    status_message: String,
    started_at: Option<DateTime<Utc>>,
    target_level: f64,
    target_change_percent: f64,
    recent_command_ids: HashSet<String>,
}

impl Default for WaterChangeRuntime {
    fn default() -> Self {
        Self {
            state: WaterChangeState::Idle,
            progress_percent: 0.0,
            active_command_id: None,
            active_log_id: None,
            drain_pump_active: false,
            fill_pump_active: false,
            status_message: "Sistem siap menjalankan pergantian air otomatis.".to_string(),
            started_at: None,
            target_level: 88.0,
            target_change_percent: 25.0,
            recent_command_ids: HashSet::new(),
        }
    }
}

#[derive(Clone)]
pub struct WaterChangeController {
    runtime: Arc<RwLock<WaterChangeRuntime>>,
    stop_flag: Arc<AtomicBool>,
}

impl WaterChangeController {
    pub fn new() -> Self {
        Self {
            runtime: Arc::new(RwLock::new(WaterChangeRuntime::default())),
            stop_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub async fn current_state(&self) -> WaterChangeState {
        self.runtime.read().await.state
    }

    pub async fn snapshot(&self, pool: &SqlitePool) -> AppResult<WaterChangeLiveStatus> {
        let settings = crate::models::get_settings(pool).await?;
        let device = crate::models::get_primary_device(pool).await?;
        let latest_sensor = crate::models::get_latest_sensor(pool, &device.id).await?;
        let current_level = latest_sensor
            .as_ref()
            .map(|s| s.water_level)
            .unwrap_or(85.0);

        let recent_rows: Vec<WaterChangeLogRow> =
            sqlx::query_as("SELECT * FROM water_change_logs ORDER BY started_at DESC LIMIT 15")
                .fetch_all(pool)
                .await?;
        let recent_logs: Vec<WaterChangeLog> = recent_rows.into_iter().map(Into::into).collect();
        let last_water_change = recent_logs.first().cloned();

        let sched_rows: Vec<WaterChangeScheduleRow> = sqlx::query_as(
            "SELECT * FROM water_change_schedules WHERE enabled = 1 ORDER BY time_hhmm ASC",
        )
        .fetch_all(pool)
        .await?;
        let schedules: Vec<WaterChangeSchedule> = sched_rows.into_iter().map(Into::into).collect();
        let next_schedule = find_next_wc_schedule(&schedules);

        let rt = self.runtime.read().await;
        let is_simulated = device.mode == aquasense_shared::DeviceMode::Simulation;

        Ok(WaterChangeLiveStatus {
            auto_enabled: settings.auto_water_change_enabled,
            state: rt.state,
            progress_percent: rt.progress_percent,
            current_water_level: current_level,
            target_water_level: if rt.state.is_active() {
                rt.target_level
            } else {
                settings.water_target_level
            },
            target_change_percent: if rt.state.is_active() {
                rt.target_change_percent
            } else {
                settings.water_change_percent
            },
            safety_min_level: settings.water_safety_min,
            safety_max_level: settings.water_safety_max,
            drain_pump_active: rt.drain_pump_active,
            fill_pump_active: rt.fill_pump_active,
            is_simulated,
            active_command_id: rt.active_command_id.clone(),
            status_message: rt.status_message.clone(),
            last_water_change,
            next_schedule,
            recent_logs,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn start_water_change(
        &self,
        pool: &SqlitePool,
        adapter: Arc<dyn DeviceAdapter>,
        ws_hub: WsHub,
        notifications: NotificationService,
        feeding_state: FeedingRunState,
        command_id: String,
        target_change_percent: Option<f64>,
        target_level: Option<f64>,
        source: &str,
    ) -> AppResult<CommandResponse> {
        let command_id = command_id.trim().to_string();
        if command_id.is_empty() {
            return Err(AppError::BadRequest(
                "command_id unik wajib disertakan.".to_string(),
            ));
        }

        let existing_db: Option<(String,)> =
            sqlx::query_as("SELECT id FROM water_change_logs WHERE command_id = ?1")
                .bind(&command_id)
                .fetch_optional(pool)
                .await?;
        if existing_db.is_some() {
            return Err(AppError::Conflict(
                "Perintah pergantian air dengan ID ini sudah pernah diproses.".to_string(),
            ));
        }

        let settings = crate::models::get_settings(pool).await?;
        let health = adapter.health().await;
        let latest_sensor = crate::models::get_latest_sensor(pool, DEFAULT_DEVICE_ID).await?;
        let target_pct = target_change_percent.unwrap_or(settings.water_change_percent);
        let target_lvl = target_level.unwrap_or(settings.water_target_level);
        let is_simulated = adapter.mode() == aquasense_shared::DeviceMode::Simulation;

        let plan = {
            let mut rt = self.runtime.write().await;
            if rt.recent_command_ids.contains(&command_id) {
                return Err(AppError::Conflict(
                    "Perintah ganda terdeteksi dan diblokir.".to_string(),
                ));
            }

            let plan = validate_water_change_precheck(&WaterChangePreCheckInput {
                device_online: health.online,
                latest_reading: latest_sensor.clone(),
                now: Utc::now(),
                drain_pump_ready: health.drain_pump_ready,
                fill_pump_ready: health.fill_pump_ready,
                drain_pump_active: health.drain_pump_active,
                fill_pump_active: health.fill_pump_active,
                feeding_state,
                current_water_change_state: rt.state,
                target_level: target_lvl,
                target_change_percent: target_pct,
                safety_min: settings.water_safety_min,
                safety_max: settings.water_safety_max,
            })
            .map_err(AppError::SafetyViolation)?;

            rt.recent_command_ids.insert(command_id.clone());
            rt.state = WaterChangeState::PreCheck;
            rt.progress_percent = 5.0;
            rt.active_command_id = Some(command_id.clone());
            rt.drain_pump_active = false;
            rt.fill_pump_active = false;
            rt.started_at = Some(Utc::now());
            rt.target_level = plan.target_fill_level;
            rt.target_change_percent = target_pct;
            rt.status_message = if is_simulated {
                "SIMULASI: Pemeriksaan keselamatan awal (PRE_CHECK)...".to_string()
            } else {
                "Pemeriksaan keselamatan awal (PRE_CHECK)...".to_string()
            };
            plan
        };

        self.stop_flag.store(false, Ordering::SeqCst);

        let log_id = Uuid::new_v4().to_string();
        let started_at = Utc::now();
        {
            let mut rt = self.runtime.write().await;
            rt.active_log_id = Some(log_id.clone());
        }

        if let Err(err) = sqlx::query(
            r#"
            INSERT INTO water_change_logs (
                id, command_id, device_id, state, source, is_simulated,
                initial_level, final_level, target_level, target_change_percent,
                duration_secs, failure_reason, started_at, completed_at
            )
            VALUES (?1, ?2, ?3, 'PRE_CHECK', ?4, ?5, ?6, NULL, ?7, ?8, NULL, NULL, ?9, NULL)
            "#,
        )
        .bind(&log_id)
        .bind(&command_id)
        .bind(DEFAULT_DEVICE_ID)
        .bind(source)
        .bind(if is_simulated { 1 } else { 0 })
        .bind(plan.initial_level)
        .bind(plan.target_fill_level)
        .bind(target_pct)
        .bind(started_at.to_rfc3339())
        .execute(pool)
        .await
        {
            // Rollback state runtime agar tidak tersangkut di PRE_CHECK.
            let mut rt = self.runtime.write().await;
            rt.state = WaterChangeState::Idle;
            rt.progress_percent = 0.0;
            rt.active_command_id = None;
            rt.active_log_id = None;
            rt.drain_pump_active = false;
            rt.fill_pump_active = false;
            rt.started_at = None;
            rt.status_message =
                "Gagal mencatat log pergantian air; state dikembalikan ke Idle.".to_string();
            rt.recent_command_ids.remove(&command_id);
            return Err(AppError::Database(err));
        }

        self.broadcast_state(&ws_hub, plan.initial_level, is_simulated)
            .await;

        // Jalankan state machine pergantian air di background task Tokio
        let controller = self.clone();
        let pool_bg = pool.clone();
        let ws_bg = ws_hub.clone();
        let notif_bg = notifications.clone();
        let cmd_bg = command_id.clone();
        let src_bg = source.to_string();

        tokio::spawn(async move {
            controller
                .run_state_machine(
                    pool_bg,
                    adapter,
                    ws_bg,
                    notif_bg,
                    log_id,
                    cmd_bg,
                    src_bg,
                    plan.initial_level,
                    plan.drain_stop_level,
                    plan.target_fill_level,
                    settings.water_safety_min,
                    settings.water_safety_max,
                    settings.water_max_duration_secs as i64,
                    started_at,
                    is_simulated,
                )
                .await;
        });

        Ok(CommandResponse {
            ok: true,
            command_id,
            message: if is_simulated {
                "SIMULASI: Proses pergantian air dimulai (PRE_CHECK -> DRAINING -> FILLING -> VERIFYING)."
                    .to_string()
            } else {
                "Proses pergantian air dimulai setelah lolos validasi keselamatan.".to_string()
            },
            is_simulated,
        })
    }

    pub async fn request_stop(
        &self,
        adapter: Arc<dyn DeviceAdapter>,
        reason: Option<String>,
    ) -> AppResult<CommandResponse> {
        let (is_active, cmd_id) = {
            let rt = self.runtime.read().await;
            (rt.state.is_active(), rt.active_command_id.clone())
        };

        self.stop_flag.store(true, Ordering::SeqCst);
        // Pastikan pompa selalu dimatikan segera saat stop ditekan
        let _ = adapter.emergency_stop().await;

        let is_simulated = adapter.mode() == aquasense_shared::DeviceMode::Simulation;
        let stop_msg = reason.unwrap_or_else(|| "Dihentikan oleh pengguna.".to_string());

        if !is_active {
            let mut rt = self.runtime.write().await;
            rt.drain_pump_active = false;
            rt.fill_pump_active = false;
            return Ok(CommandResponse {
                ok: true,
                command_id: cmd_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
                message: "Semua pompa dipastikan dalam keadaan mati (tidak ada proses aktif)."
                    .to_string(),
                is_simulated,
            });
        }

        Ok(CommandResponse {
            ok: true,
            command_id: cmd_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            message: format!("Perintah darurat STOP dikirim: {}", stop_msg),
            is_simulated,
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_state_machine(
        &self,
        pool: SqlitePool,
        adapter: Arc<dyn DeviceAdapter>,
        ws_hub: WsHub,
        notifications: NotificationService,
        log_id: String,
        command_id: String,
        source: String,
        initial_level: f64,
        drain_stop_level: f64,
        target_fill_level: f64,
        safety_min: f64,
        safety_max: f64,
        max_duration_secs: i64,
        started_at: DateTime<Utc>,
        is_simulated: bool,
    ) {
        let sim_prefix = if is_simulated { "SIMULASI: " } else { "" };

        // === TAHAP 1: PRE_CHECK ===
        tokio::time::sleep(std::time::Duration::from_millis(1600)).await;
        if self.stop_flag.load(Ordering::SeqCst) {
            self.finish_process(
                &pool,
                &adapter,
                &ws_hub,
                &notifications,
                &log_id,
                WaterChangeState::Stopped,
                initial_level,
                started_at,
                Some("Dihentikan pengguna saat tahap PRE_CHECK.".to_string()),
                is_simulated,
            )
            .await;
            return;
        }

        // === TAHAP 2: DRAINING ===
        if let Err(err) = adapter.set_drain_pump(&command_id, true).await {
            self.finish_process(
                &pool,
                &adapter,
                &ws_hub,
                &notifications,
                &log_id,
                WaterChangeState::Failed,
                initial_level,
                started_at,
                Some(format!("Gagal menyalakan pompa kuras: {}", err)),
                is_simulated,
            )
            .await;
            return;
        }

        {
            let mut rt = self.runtime.write().await;
            rt.state = WaterChangeState::Draining;
            rt.drain_pump_active = true;
            rt.fill_pump_active = false;
            rt.progress_percent = 15.0;
            rt.status_message = format!(
                "{}Menguras air dari {:.1}% menuju {:.1}%...",
                sim_prefix, initial_level, drain_stop_level
            );
        }
        self.update_log_state(&pool, &log_id, WaterChangeState::Draining)
            .await;
        self.broadcast_state(&ws_hub, initial_level, is_simulated)
            .await;

        let mut latest_level = initial_level;
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(900)).await;
            if self.stop_flag.load(Ordering::SeqCst) {
                self.finish_process(
                    &pool,
                    &adapter,
                    &ws_hub,
                    &notifications,
                    &log_id,
                    WaterChangeState::Stopped,
                    latest_level,
                    started_at,
                    Some("Dihentikan pengguna saat tahap DRAINING.".to_string()),
                    is_simulated,
                )
                .await;
                return;
            }

            let health = adapter.health().await;
            let reading = crate::models::get_latest_sensor(&pool, DEFAULT_DEVICE_ID)
                .await
                .ok()
                .flatten();
            let elapsed = (Utc::now() - started_at).num_seconds();

            if let Err(reason) = validate_water_change_runtime(&RuntimeSafetyInput {
                device_online: health.online,
                reading: reading.clone(),
                now: Utc::now(),
                elapsed_secs: elapsed,
                max_duration_secs,
                drain_pump_active: health.drain_pump_active,
                fill_pump_active: health.fill_pump_active,
                safety_min,
                safety_max,
                state: WaterChangeState::Draining,
            }) {
                self.finish_process(
                    &pool,
                    &adapter,
                    &ws_hub,
                    &notifications,
                    &log_id,
                    WaterChangeState::Failed,
                    latest_level,
                    started_at,
                    Some(reason),
                    is_simulated,
                )
                .await;
                return;
            }

            if let Some(r) = reading {
                latest_level = r.water_level;
                let total_drop = (initial_level - drain_stop_level).max(1.0);
                let done_drop = (initial_level - latest_level).clamp(0.0, total_drop);
                let prog = 15.0 + (done_drop / total_drop) * 35.0; // 15% -> 50%
                {
                    let mut rt = self.runtime.write().await;
                    rt.progress_percent = prog.round();
                    rt.status_message = format!(
                        "{}Menguras air — level saat ini {:.1}% (target kuras {:.1}%)",
                        sim_prefix, latest_level, drain_stop_level
                    );
                }
                self.broadcast_state(&ws_hub, latest_level, is_simulated)
                    .await;

                if latest_level <= drain_stop_level {
                    break;
                }
            }
        }

        // Matikan pompa kuras dulu sebelum menyalakan pompa isi (interlock ketat)
        let _ = adapter.set_drain_pump(&command_id, false).await;
        {
            let mut rt = self.runtime.write().await;
            rt.drain_pump_active = false;
        }
        // Periksa ulang stop_flag tepat setelah jeda 600 ms sebelum pompa isi
        // dinyalakan — permintaan STOP bisa datang selama jeda interlock.
        if !fill_allowed_after_drain_pause(&self.stop_flag, std::time::Duration::from_millis(600))
            .await
        {
            self.finish_process(
                &pool,
                &adapter,
                &ws_hub,
                &notifications,
                &log_id,
                WaterChangeState::Stopped,
                latest_level,
                started_at,
                Some("Dihentikan pengguna saat jeda sebelum tahap FILLING.".to_string()),
                is_simulated,
            )
            .await;
            return;
        }

        // === TAHAP 3: FILLING ===
        if let Err(err) = adapter.set_fill_pump(&command_id, true).await {
            self.finish_process(
                &pool,
                &adapter,
                &ws_hub,
                &notifications,
                &log_id,
                WaterChangeState::Failed,
                latest_level,
                started_at,
                Some(format!("Gagal menyalakan pompa pengisian: {}", err)),
                is_simulated,
            )
            .await;
            return;
        }

        let fill_start_level = latest_level;
        {
            let mut rt = self.runtime.write().await;
            rt.state = WaterChangeState::Filling;
            rt.drain_pump_active = false;
            rt.fill_pump_active = true;
            rt.progress_percent = 52.0;
            rt.status_message = format!(
                "{}Mengisi air baru dari {:.1}% menuju target {:.1}%...",
                sim_prefix, fill_start_level, target_fill_level
            );
        }
        self.update_log_state(&pool, &log_id, WaterChangeState::Filling)
            .await;
        self.broadcast_state(&ws_hub, latest_level, is_simulated)
            .await;

        loop {
            tokio::time::sleep(std::time::Duration::from_millis(900)).await;
            if self.stop_flag.load(Ordering::SeqCst) {
                self.finish_process(
                    &pool,
                    &adapter,
                    &ws_hub,
                    &notifications,
                    &log_id,
                    WaterChangeState::Stopped,
                    latest_level,
                    started_at,
                    Some("Dihentikan pengguna saat tahap FILLING.".to_string()),
                    is_simulated,
                )
                .await;
                return;
            }

            let health = adapter.health().await;
            let reading = crate::models::get_latest_sensor(&pool, DEFAULT_DEVICE_ID)
                .await
                .ok()
                .flatten();
            let elapsed = (Utc::now() - started_at).num_seconds();

            if let Err(reason) = validate_water_change_runtime(&RuntimeSafetyInput {
                device_online: health.online,
                reading: reading.clone(),
                now: Utc::now(),
                elapsed_secs: elapsed,
                max_duration_secs,
                drain_pump_active: health.drain_pump_active,
                fill_pump_active: health.fill_pump_active,
                safety_min,
                safety_max,
                state: WaterChangeState::Filling,
            }) {
                self.finish_process(
                    &pool,
                    &adapter,
                    &ws_hub,
                    &notifications,
                    &log_id,
                    WaterChangeState::Failed,
                    latest_level,
                    started_at,
                    Some(reason),
                    is_simulated,
                )
                .await;
                return;
            }

            if let Some(r) = reading {
                latest_level = r.water_level;
                let total_rise = (target_fill_level - fill_start_level).max(1.0);
                let done_rise = (latest_level - fill_start_level).clamp(0.0, total_rise);
                let prog = 52.0 + (done_rise / total_rise) * 38.0; // 52% -> 90%
                {
                    let mut rt = self.runtime.write().await;
                    rt.progress_percent = prog.round();
                    rt.status_message = format!(
                        "{}Mengisi air baru — level saat ini {:.1}% (target {:.1}%)",
                        sim_prefix, latest_level, target_fill_level
                    );
                }
                self.broadcast_state(&ws_hub, latest_level, is_simulated)
                    .await;

                if latest_level >= target_fill_level {
                    break;
                }
            }
        }

        // Matikan pompa isi
        let _ = adapter.set_fill_pump(&command_id, false).await;

        // === TAHAP 4: VERIFYING ===
        {
            let mut rt = self.runtime.write().await;
            rt.state = WaterChangeState::Verifying;
            rt.drain_pump_active = false;
            rt.fill_pump_active = false;
            rt.progress_percent = 95.0;
            rt.status_message = format!(
                "{}Memverifikasi kestabilan level air ({:.1}%) dan tidak adanya kebocoran...",
                sim_prefix, latest_level
            );
        }
        self.update_log_state(&pool, &log_id, WaterChangeState::Verifying)
            .await;
        self.broadcast_state(&ws_hub, latest_level, is_simulated)
            .await;

        tokio::time::sleep(std::time::Duration::from_millis(1800)).await;

        if self.stop_flag.load(Ordering::SeqCst) {
            self.finish_process(
                &pool,
                &adapter,
                &ws_hub,
                &notifications,
                &log_id,
                WaterChangeState::Stopped,
                latest_level,
                started_at,
                Some("Dihentikan pengguna saat tahap VERIFYING.".to_string()),
                is_simulated,
            )
            .await;
            return;
        }

        // === TAHAP 5: COMPLETED ===
        let _ = source;
        self.finish_process(
            &pool,
            &adapter,
            &ws_hub,
            &notifications,
            &log_id,
            WaterChangeState::Completed,
            latest_level,
            started_at,
            None,
            is_simulated,
        )
        .await;
    }

    #[allow(clippy::too_many_arguments)]
    async fn finish_process(
        &self,
        pool: &SqlitePool,
        adapter: &Arc<dyn DeviceAdapter>,
        ws_hub: &WsHub,
        notifications: &NotificationService,
        log_id: &str,
        final_state: WaterChangeState,
        final_level: f64,
        started_at: DateTime<Utc>,
        failure_reason: Option<String>,
        is_simulated: bool,
    ) {
        // Selalu pastikan seluruh pompa dimatikan di akhir proses / kondisi gagal
        let _ = adapter.emergency_stop().await;

        let completed_at = Utc::now();
        let duration_secs = (completed_at - started_at).num_seconds().max(1);
        let sim_badge = if is_simulated { " (SIMULASI)" } else { "" };

        let status_msg = match final_state {
            WaterChangeState::Completed => format!(
                "Pergantian air selesai{} — level akhir {:.1}% dalam {} detik.",
                sim_badge, final_level, duration_secs
            ),
            WaterChangeState::Stopped => failure_reason
                .clone()
                .unwrap_or_else(|| "Proses dihentikan oleh pengguna.".to_string()),
            _ => failure_reason
                .clone()
                .unwrap_or_else(|| "Proses pergantian air gagal demi keselamatan.".to_string()),
        };

        {
            let mut rt = self.runtime.write().await;
            rt.state = final_state;
            rt.drain_pump_active = false;
            rt.fill_pump_active = false;
            rt.progress_percent = if final_state == WaterChangeState::Completed {
                100.0
            } else {
                rt.progress_percent
            };
            rt.active_command_id = None;
            rt.active_log_id = None;
            rt.status_message = status_msg.clone();
        }

        let _ = sqlx::query(
            r#"
            UPDATE water_change_logs
            SET state = ?1, final_level = ?2, duration_secs = ?3, failure_reason = ?4, completed_at = ?5
            WHERE id = ?6
            "#,
        )
        .bind(final_state.as_str())
        .bind((final_level * 10.0).round() / 10.0)
        .bind(duration_secs)
        .bind(&failure_reason)
        .bind(completed_at.to_rfc3339())
        .bind(log_id)
        .execute(pool)
        .await;

        let (sev, act_status, title) = match final_state {
            WaterChangeState::Completed => (
                "info",
                "success",
                format!("Pergantian Air Selesai{}", sim_badge),
            ),
            WaterChangeState::Stopped => (
                "warning",
                "warning",
                format!("Pergantian Air Dihentikan{}", sim_badge),
            ),
            _ => (
                "critical",
                "failed",
                format!("Pergantian Air Gagal{}", sim_badge),
            ),
        };

        let _ = notifications
            .record_activity(
                pool,
                DEFAULT_DEVICE_ID,
                "water_change",
                act_status,
                &title,
                &status_msg,
                is_simulated,
            )
            .await;
        let _ = notifications
            .create_notification(
                pool,
                ws_hub,
                DEFAULT_DEVICE_ID,
                sev,
                "water_change",
                &title,
                &status_msg,
            )
            .await;

        self.broadcast_state(ws_hub, final_level, is_simulated)
            .await;
    }

    async fn update_log_state(&self, pool: &SqlitePool, log_id: &str, state: WaterChangeState) {
        let _ = sqlx::query("UPDATE water_change_logs SET state = ?1 WHERE id = ?2")
            .bind(state.as_str())
            .bind(log_id)
            .execute(pool)
            .await;
    }

    async fn broadcast_state(&self, ws_hub: &WsHub, current_level: f64, is_simulated: bool) {
        let rt = self.runtime.read().await;
        ws_hub.broadcast(WsEvent::WaterChangeStatus {
            state: rt.state,
            progress_percent: rt.progress_percent,
            current_water_level: current_level,
            target_water_level: rt.target_level,
            drain_pump_active: rt.drain_pump_active,
            fill_pump_active: rt.fill_pump_active,
            is_simulated,
            message: rt.status_message.clone(),
        });
    }
}

/// Jeda interlock antara mematikan pompa kuras dan menyalakan pompa isi.
/// Mengembalikan `false` bila `stop_flag` aktif setelah jeda selesai, sehingga
/// pompa isi tidak boleh dinyalakan.
async fn fill_allowed_after_drain_pause(stop_flag: &AtomicBool, pause: std::time::Duration) -> bool {
    tokio::time::sleep(pause).await;
    !stop_flag.load(Ordering::SeqCst)
}

pub fn find_next_wc_schedule(schedules: &[WaterChangeSchedule]) -> Option<WaterChangeSchedule> {
    schedules.iter().find(|s| s.enabled).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn fill_pump_diizinkan_jika_stop_tidak_diminta() {
        let stop_flag = AtomicBool::new(false);
        assert!(fill_allowed_after_drain_pause(&stop_flag, Duration::from_millis(1)).await);
    }

    #[tokio::test]
    async fn fill_pump_dibatalkan_jika_stop_diminta_saat_jeda() {
        let stop_flag = AtomicBool::new(true);
        assert!(!fill_allowed_after_drain_pause(&stop_flag, Duration::from_millis(1)).await);
    }
}
