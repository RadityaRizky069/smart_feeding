use crate::app::AppState;
use crate::database::DEFAULT_DEVICE_ID;
use crate::models::{FeedingScheduleRow, WaterChangeScheduleRow};
use aquasense_shared::{DeviceMode, FeedingSchedule, SensorReading, WaterChangeSchedule, WsEvent};
use chrono::{Datelike, Duration, Utc, Weekday};
use uuid::Uuid;

fn weekday_id(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Mon => "Sen",
        Weekday::Tue => "Sel",
        Weekday::Wed => "Rab",
        Weekday::Thu => "Kam",
        Weekday::Fri => "Jum",
        Weekday::Sat => "Sab",
        Weekday::Sun => "Min",
    }
}

/// Menjalankan loop telemetri real-time + evaluasi notifikasi + penjadwalan otomatis.
pub fn spawn_background_loops(state: AppState) {
    // 0. Bridge MQTT: sesi persisten ke broker + subscribe telemetry/status/ack
    crate::mqtt::MqttBridge::new(
        state.mqtt.clone(),
        state.pool.clone(),
        state.ws_hub.clone(),
        state.notifications.clone(),
    )
    .spawn();

    // 0b. Simulator perangkat virtual (opsional): pulihkan preferensi dari DB saat boot
    // sehingga Hardware Mode bisa diuji ujung-ke-ujung tanpa ESP32 sungguhan.
    let sim = state.mqtt_device_sim.clone();
    let sim_pool = state.pool.clone();
    tokio::spawn(async move {
        if !crate::models::device_sim_enabled(&sim_pool).await {
            return;
        }
        match sim.start().await {
            Ok(()) => {
                tracing::info!("Simulator perangkat MQTT diaktifkan dari preferensi tersimpan")
            }
            Err(err) => tracing::warn!(error = %err, "Gagal memulai simulator perangkat MQTT"),
        }
    });

    // 1. Telemetry & Simulation loop (setiap 2 detik saat aktif, hemat resource)
    let state_tel = state.clone();
    tokio::spawn(async move {
        let mut tick_counter: u64 = 0;
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(2));
        loop {
            interval.tick().await;
            tick_counter = tick_counter.wrapping_add(1);

            let device = match crate::models::get_primary_device(&state_tel.pool).await {
                Ok(d) => d,
                Err(_) => continue,
            };

            // Di Hardware Mode, `read_telemetry` hanya mengembalikan telemetri MQTT
            // yang **baru** (bendera dirty dikonsumsi di dalamnya), sehingga setiap
            // sampel baru wajib langsung disimpan — tidak boleh gugur oleh jadwal tick.
            let mut is_new_hw_reading = false;
            let telemetry = if device.mode == DeviceMode::Simulation {
                state_tel.simulator.step().await
            } else {
                match state_tel.active_adapter().await.read_telemetry().await {
                    Ok(t) => {
                        is_new_hw_reading = true;
                        t
                    }
                    Err(_) => continue,
                }
            };

            // Simpan ke DB setiap tick (atau minimal selalu update saat water change aktif / tiap 3 tick)
            let wc_active = state_tel.water_change.current_state().await.is_active();
            let should_persist =
                is_new_hw_reading || wc_active || tick_counter % 3 == 0 || tick_counter == 1;

            let recorded_id = if should_persist {
                let res = sqlx::query(
                    r#"
                    INSERT INTO sensor_readings (
                        device_id, temperature, ph, water_level, turbidity, dissolved_oxygen,
                        leak_detected, sensor_error, is_simulated, recorded_at
                    )
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                    "#,
                )
                .bind(&telemetry.device_id)
                .bind(telemetry.temperature)
                .bind(telemetry.ph)
                .bind(telemetry.water_level)
                .bind(telemetry.turbidity)
                .bind(telemetry.dissolved_oxygen)
                .bind(if telemetry.leak_detected { 1 } else { 0 })
                .bind(if telemetry.sensor_error { 1 } else { 0 })
                .bind(if telemetry.is_simulated { 1 } else { 0 })
                .bind(telemetry.recorded_at.to_rfc3339())
                .execute(&state_tel.pool)
                .await;

                // Update last_seen pada device
                let _ =
                    sqlx::query("UPDATE devices SET last_seen = ?1, updated_at = ?1 WHERE id = ?2")
                        .bind(telemetry.recorded_at.to_rfc3339())
                        .bind(DEFAULT_DEVICE_ID)
                        .execute(&state_tel.pool)
                        .await;

                // Jaga ukuran histori agar tetap ringan (simpan maks 4000 titik terbaru)
                if tick_counter % 150 == 0 {
                    let _ = sqlx::query(
                        r#"
                        DELETE FROM sensor_readings
                        WHERE id NOT IN (
                            SELECT id FROM sensor_readings ORDER BY recorded_at DESC, id DESC LIMIT 4000
                        )
                        "#,
                    )
                    .execute(&state_tel.pool)
                    .await;
                }

                res.map(|r| r.last_insert_rowid()).unwrap_or(0)
            } else {
                0
            };

            let reading = SensorReading {
                id: recorded_id,
                device_id: telemetry.device_id,
                temperature: telemetry.temperature,
                ph: telemetry.ph,
                water_level: telemetry.water_level,
                turbidity: telemetry.turbidity,
                dissolved_oxygen: telemetry.dissolved_oxygen,
                leak_detected: telemetry.leak_detected,
                sensor_error: telemetry.sensor_error,
                is_simulated: telemetry.is_simulated,
                recorded_at: telemetry.recorded_at,
            };

            state_tel
                .ws_hub
                .broadcast(WsEvent::SensorUpdate(reading.clone()));

            if let Ok(settings) = crate::models::get_settings(&state_tel.pool).await {
                state_tel
                    .notifications
                    .evaluate_sensor_alerts(
                        &state_tel.pool,
                        &state_tel.ws_hub,
                        &reading,
                        &settings,
                        wc_active,
                    )
                    .await;
            }
        }
    });

    // 2. Automation Schedule Runner (memeriksa jadwal setiap 30 detik)
    let state_sched = state;
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            interval.tick().await;
            let Ok(settings) = crate::models::get_settings(&state_sched.pool).await else {
                continue;
            };

            let now_utc = Utc::now();
            let now_local = now_utc + Duration::hours(7); // WIB Asia/Jakarta default
            let hhmm = now_local.format("%H:%M").to_string();
            let today_label = weekday_id(now_local.weekday());

            // Automatic Feeding Schedules
            if settings.auto_feeding_enabled {
                if let Ok(rows) = sqlx::query_as::<_, FeedingScheduleRow>(
                    "SELECT * FROM feeding_schedules WHERE enabled = 1",
                )
                .fetch_all(&state_sched.pool)
                .await
                {
                    for row in rows {
                        let sched: FeedingSchedule = row.into();
                        let day_matches =
                            sched.days.is_empty() || sched.days.iter().any(|d| d == today_label);
                        let recently_triggered = sched
                            .last_triggered_at
                            .map(|last| (now_utc - last).num_seconds() < 90)
                            .unwrap_or(false);

                        if day_matches && sched.time_hhmm == hhmm && !recently_triggered {
                            // Gate yang sama dengan route manual mencegah TOCTOU
                            // antara feeding dan water change.
                            let _gate = state_sched.automation_gate.lock().await;
                            let adapter = state_sched.active_adapter().await;
                            let wc_state = state_sched.water_change.current_state().await;
                            let cmd_id = format!("sched-feed-{}", Uuid::new_v4());
                            if state_sched
                                .feeding
                                .trigger_feeding(
                                    &state_sched.pool,
                                    adapter,
                                    state_sched.simulator.clone(),
                                    state_sched.ws_hub.clone(),
                                    state_sched.notifications.clone(),
                                    wc_state,
                                    cmd_id,
                                    sched.portion_size.clone(),
                                    sched.portion_grams,
                                    "Automatic",
                                )
                                .await
                                .is_ok()
                            {
                                let _ = sqlx::query(
                                    "UPDATE feeding_schedules SET last_triggered_at = ?1 WHERE id = ?2",
                                )
                                .bind(now_utc.to_rfc3339())
                                .bind(&sched.id)
                                .execute(&state_sched.pool)
                                .await;
                            }
                        }
                    }
                }
            }

            // Automatic Water Change Schedules
            if settings.auto_water_change_enabled {
                if let Ok(rows) = sqlx::query_as::<_, WaterChangeScheduleRow>(
                    "SELECT * FROM water_change_schedules WHERE enabled = 1",
                )
                .fetch_all(&state_sched.pool)
                .await
                {
                    for row in rows {
                        let sched: WaterChangeSchedule = row.into();
                        let day_matches =
                            sched.days.is_empty() || sched.days.iter().any(|d| d == today_label);
                        let recently_triggered = sched
                            .last_triggered_at
                            .map(|last| (now_utc - last).num_seconds() < 90)
                            .unwrap_or(false);

                        if day_matches && sched.time_hhmm == hhmm && !recently_triggered {
                            let _gate = state_sched.automation_gate.lock().await;
                            let adapter = state_sched.active_adapter().await;
                            let feed_state = state_sched.feeding.current_state().await;
                            let cmd_id = format!("sched-wc-{}", Uuid::new_v4());
                            if state_sched
                                .water_change
                                .start_water_change(
                                    &state_sched.pool,
                                    adapter,
                                    state_sched.ws_hub.clone(),
                                    state_sched.notifications.clone(),
                                    feed_state,
                                    cmd_id,
                                    Some(sched.target_change_percent),
                                    Some(sched.target_level_percent),
                                    "Automatic",
                                )
                                .await
                                .is_ok()
                            {
                                let _ = sqlx::query(
                                    "UPDATE water_change_schedules SET last_triggered_at = ?1 WHERE id = ?2",
                                )
                                .bind(now_utc.to_rfc3339())
                                .bind(&sched.id)
                                .execute(&state_sched.pool)
                                .await;
                            }
                        }
                    }
                }
            }
        }
    });
}
