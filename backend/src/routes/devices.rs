use crate::app::AppState;
use crate::database::DEFAULT_DEVICE_ID;
use crate::error::{AppError, AppResult};
use crate::models::DeviceRow;
use crate::services::auth::AuthUser;
use aquasense_shared::{
    CommandResponse, DeviceInfo, DeviceMode, DevicesResponse, MqttSimulatorRequest,
    MqttSimulatorStatus, MqttTestResponse, SensorReading, SwitchModeRequest, WsEvent,
};
use axum::{extract::State, Json};
use chrono::Utc;
use uuid::Uuid;

pub async fn list_devices(State(state): State<AppState>) -> AppResult<Json<DevicesResponse>> {
    let rows: Vec<DeviceRow> = sqlx::query_as("SELECT * FROM devices ORDER BY created_at ASC")
        .fetch_all(&state.pool)
        .await?;
    let devices: Vec<DeviceInfo> = rows.into_iter().map(Into::into).collect();
    let (verified, status) = state.mqtt.status_info().await;
    let mqtt = state.mqtt.config().to_public(verified, &status);

    Ok(Json(DevicesResponse { devices, mqtt }))
}

pub async fn test_mqtt(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<MqttTestResponse>> {
    let res = state.mqtt.test_connection().await;
    let now = Utc::now().to_rfc3339();
    let mqtt_status = if res.verified {
        "connected_verified"
    } else {
        "disconnected"
    };

    sqlx::query(
        "UPDATE devices SET mqtt_verified = ?1, mqtt_status = ?2, updated_at = ?3 WHERE id = ?4",
    )
    .bind(if res.verified { 1 } else { 0 })
    .bind(mqtt_status)
    .bind(&now)
    .bind(DEFAULT_DEVICE_ID)
    .execute(&state.pool)
    .await?;

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "device_status",
            if res.verified { "success" } else { "warning" },
            "Pengujian Koneksi MQTT",
            &res.message,
            false,
        )
        .await;

    if let Ok(device) = crate::models::get_primary_device(&state.pool).await {
        state.ws_hub.broadcast(WsEvent::DeviceStatus(device));
    }

    Ok(Json(res))
}

/// Status simulator perangkat virtual — berguna untuk memastikan broker sudah
/// dilayani sebelum menyalakan Hardware Mode.
pub async fn mqtt_simulator_status(
    State(state): State<AppState>,
) -> AppResult<Json<MqttSimulatorStatus>> {
    let mut status = state.mqtt_device_sim.status().await;
    status.enabled = crate::models::device_sim_enabled(&state.pool).await;
    Ok(Json(status))
}

/// Aktif/nonaktifkan simulator perangkat virtual. Preferensi disimpan di database
/// sehingga ikut dipulihkan pada boot berikutnya.
pub async fn set_mqtt_simulator(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<MqttSimulatorRequest>,
) -> AppResult<Json<MqttSimulatorStatus>> {
    sqlx::query("UPDATE devices SET sim_device_enabled = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(if req.enabled { 1 } else { 0 })
        .bind(Utc::now().to_rfc3339())
        .bind(DEFAULT_DEVICE_ID)
        .execute(&state.pool)
        .await?;

    state
        .mqtt_device_sim
        .set_enabled(req.enabled)
        .await
        .map_err(|err| AppError::Internal(err.to_string()))?;

    let (title, details) = if req.enabled {
        (
            "Simulator Perangkat Diaktifkan",
            "Virtual ESP32 mulai mempublikasikan telemetri ke broker MQTT.",
        )
    } else {
        (
            "Simulator Perangkat Dinonaktifkan",
            "Sesi virtual ESP32 dihentikan dan topik status dikirim offline.",
        )
    };
    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "device_status",
            "success",
            title,
            details,
            false,
        )
        .await;

    let mut status = state.mqtt_device_sim.status().await;
    status.enabled = req.enabled;
    Ok(Json(status))
}

pub async fn switch_mode(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<SwitchModeRequest>,
) -> AppResult<Json<DeviceInfo>> {
    let device = crate::models::get_primary_device(&state.pool).await?;

    if req.mode == DeviceMode::Hardware {
        let (mqtt_verified, _) = state.mqtt.status_info().await;
        if !mqtt_verified || !device.mqtt_verified {
            return Err(AppError::SafetyViolation(
                "Hardware Mode tidak dapat diaktifkan sebelum koneksi broker MQTT diuji dan status perangkat diverifikasi."
                    .to_string(),
            ));
        }
    }

    // Pastikan tidak ada proses water change aktif saat pindah mode
    if state.water_change.current_state().await.is_active() {
        return Err(AppError::Conflict(
            "Hentikan proses pergantian air terlebih dahulu sebelum mengganti mode perangkat."
                .to_string(),
        ));
    }

    let now = Utc::now().to_rfc3339();
    let mqtt_status = if req.mode == DeviceMode::Simulation {
        "standby_simulation"
    } else {
        "connected_verified"
    };
    // Mode simulasi selalu dianggap online; Hardware Mode mengikuti kenyataan
    // di lapangan lalu disempurnakan lagi oleh loop watchdog bridge.
    let connection_status = if req.mode == DeviceMode::Simulation {
        "online".to_string()
    } else if state.mqtt.device_is_online().await {
        "online".to_string()
    } else {
        "offline".to_string()
    };

    sqlx::query(
        "UPDATE devices SET mode = ?1, mqtt_status = ?2, connection_status = ?3, updated_at = ?4 WHERE id = ?5",
    )
    .bind(req.mode.as_str())
    .bind(mqtt_status)
    .bind(&connection_status)
    .bind(&now)
    .bind(DEFAULT_DEVICE_ID)
    .execute(&state.pool)
    .await?;

    let updated = crate::models::get_primary_device(&state.pool).await?;
    state
        .ws_hub
        .broadcast(WsEvent::DeviceStatus(updated.clone()));

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "device_status",
            "success",
            "Perubahan Mode Perangkat",
            &format!("Mode perangkat diubah menjadi {:?}.", req.mode),
            req.mode == DeviceMode::Simulation,
        )
        .await;

    Ok(Json(updated))
}

pub async fn reset_simulator(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<CommandResponse>> {
    // Jangan pernah mereset simulator saat perangkat fisik sedang aktif:
    // perintah ini juga memanggil request_stop yang mematikan pompa hardware.
    let device = crate::models::get_primary_device(&state.pool).await?;
    if device.mode == DeviceMode::Hardware {
        return Err(AppError::Conflict(
            "Reset simulator ditolak saat perangkat berada di Hardware Mode. Pindahkan ke Simulation Mode terlebih dahulu."
                .to_string(),
        ));
    }

    // Hentikan proses water change bila sedang aktif
    let _ = state
        .water_change
        .request_stop(
            state.active_adapter().await,
            Some("Reset simulasi oleh pengguna.".to_string()),
        )
        .await;

    let telemetry = state.simulator.reset().await;

    let res = sqlx::query(
        r#"
        INSERT INTO sensor_readings (
            device_id, temperature, ph, water_level, turbidity, dissolved_oxygen,
            leak_detected, sensor_error, is_simulated, recorded_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0, 1, ?7)
        "#,
    )
    .bind(&telemetry.device_id)
    .bind(telemetry.temperature)
    .bind(telemetry.ph)
    .bind(telemetry.water_level)
    .bind(telemetry.turbidity)
    .bind(telemetry.dissolved_oxygen)
    .bind(telemetry.recorded_at.to_rfc3339())
    .execute(&state.pool)
    .await?;

    let reading = SensorReading {
        id: res.last_insert_rowid(),
        device_id: telemetry.device_id,
        temperature: telemetry.temperature,
        ph: telemetry.ph,
        water_level: telemetry.water_level,
        turbidity: telemetry.turbidity,
        dissolved_oxygen: telemetry.dissolved_oxygen,
        leak_detected: false,
        sensor_error: false,
        is_simulated: true,
        recorded_at: telemetry.recorded_at,
    };

    state.ws_hub.broadcast(WsEvent::SensorUpdate(reading));

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "system",
            "success",
            "Reset Simulasi Akuarium",
            "Nilai sensor simulasi dikembalikan ke kondisi awal (27.3°C, pH 7.18, Air 86.5%).",
            true,
        )
        .await;

    Ok(Json(CommandResponse {
        ok: true,
        command_id: Uuid::new_v4().to_string(),
        message: "Simulasi berhasil direset ke kondisi awal optimal.".to_string(),
        is_simulated: true,
    }))
}
