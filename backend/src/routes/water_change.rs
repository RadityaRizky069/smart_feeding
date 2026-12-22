use crate::app::AppState;
use crate::automation::safety::validate_time_hhmm;
use crate::database::DEFAULT_DEVICE_ID;
use crate::error::{AppError, AppResult};
use crate::models::WaterChangeScheduleRow;
use crate::services::auth::AuthUser;
use aquasense_shared::{
    CommandResponse, StartWaterChangeRequest, StopWaterChangeRequest, ToggleAutomationRequest,
    UpsertWaterChangeScheduleRequest, WaterChangeLiveStatus, WaterChangeSchedule,
};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use uuid::Uuid;

pub async fn status(State(state): State<AppState>) -> AppResult<Json<WaterChangeLiveStatus>> {
    let snap = state.water_change.snapshot(&state.pool).await?;
    Ok(Json(snap))
}

pub async fn list_schedules(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<WaterChangeSchedule>>> {
    let rows: Vec<WaterChangeScheduleRow> =
        sqlx::query_as("SELECT * FROM water_change_schedules ORDER BY time_hhmm ASC")
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

fn validate_wc_schedule_req(req: &UpsertWaterChangeScheduleRequest) -> AppResult<()> {
    if req.label.trim().is_empty() || req.label.len() > 60 {
        return Err(AppError::BadRequest(
            "Nama jadwal pergantian air wajib diisi.".to_string(),
        ));
    }
    validate_time_hhmm(&req.time_hhmm).map_err(AppError::BadRequest)?;
    if req.target_change_percent < 5.0 || req.target_change_percent > 50.0 {
        return Err(AppError::BadRequest(
            "Target pergantian air harus antara 5% – 50%.".to_string(),
        ));
    }
    if req.target_level_percent < 50.0 || req.target_level_percent > 96.0 {
        return Err(AppError::BadRequest(
            "Target level air harus antara 50% – 96%.".to_string(),
        ));
    }
    Ok(())
}

pub async fn create_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<UpsertWaterChangeScheduleRequest>,
) -> AppResult<Json<WaterChangeSchedule>> {
    validate_wc_schedule_req(&req)?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let days_csv = if req.days.is_empty() {
        "Min".to_string()
    } else {
        req.days.join(",")
    };

    sqlx::query(
        r#"
        INSERT INTO water_change_schedules (
            id, device_id, label, time_hhmm, days_csv, target_change_percent,
            target_level_percent, enabled, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
        "#,
    )
    .bind(&id)
    .bind(DEFAULT_DEVICE_ID)
    .bind(req.label.trim())
    .bind(&req.time_hhmm)
    .bind(&days_csv)
    .bind(req.target_change_percent)
    .bind(req.target_level_percent)
    .bind(if req.enabled { 1 } else { 0 })
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let row: WaterChangeScheduleRow =
        sqlx::query_as("SELECT * FROM water_change_schedules WHERE id = ?1")
            .bind(&id)
            .fetch_one(&state.pool)
            .await?;

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "water_change",
            "success",
            "Jadwal Pergantian Air Ditambahkan",
            &format!(
                "Jadwal '{}' pukul {} ({:.0}% pergantian) disimpan.",
                req.label, req.time_hhmm, req.target_change_percent
            ),
            true,
        )
        .await;

    Ok(Json(row.into()))
}

pub async fn update_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertWaterChangeScheduleRequest>,
) -> AppResult<Json<WaterChangeSchedule>> {
    validate_wc_schedule_req(&req)?;
    let now = Utc::now().to_rfc3339();
    let days_csv = if req.days.is_empty() {
        "Min".to_string()
    } else {
        req.days.join(",")
    };

    let result = sqlx::query(
        r#"
        UPDATE water_change_schedules
        SET label = ?1, time_hhmm = ?2, days_csv = ?3, target_change_percent = ?4,
            target_level_percent = ?5, enabled = ?6, updated_at = ?7
        WHERE id = ?8
        "#,
    )
    .bind(req.label.trim())
    .bind(&req.time_hhmm)
    .bind(&days_csv)
    .bind(req.target_change_percent)
    .bind(req.target_level_percent)
    .bind(if req.enabled { 1 } else { 0 })
    .bind(&now)
    .bind(&id)
    .execute(&state.pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Jadwal pergantian air tidak ditemukan.".to_string(),
        ));
    }

    let row: WaterChangeScheduleRow =
        sqlx::query_as("SELECT * FROM water_change_schedules WHERE id = ?1")
            .bind(&id)
            .fetch_one(&state.pool)
            .await?;

    Ok(Json(row.into()))
}

pub async fn delete_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let result = sqlx::query("DELETE FROM water_change_schedules WHERE id = ?1")
        .bind(&id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Jadwal pergantian air tidak ditemukan.".to_string(),
        ));
    }

    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn start(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<StartWaterChangeRequest>,
) -> AppResult<Json<CommandResponse>> {
    // Serialisasi dengan perintah feeding agar status pakan yang dibaca di sini
    // tidak bisa berubah di antara validasi dan start (TOCTOU).
    let _gate = state.automation_gate.lock().await;
    let adapter = state.active_adapter().await;
    let feed_state = state.feeding.current_state().await;

    let res = state
        .water_change
        .start_water_change(
            &state.pool,
            adapter,
            state.ws_hub.clone(),
            state.notifications.clone(),
            feed_state,
            req.command_id,
            req.target_change_percent,
            req.target_level,
            "Manual",
        )
        .await?;

    Ok(Json(res))
}

pub async fn stop(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<StopWaterChangeRequest>,
) -> AppResult<Json<CommandResponse>> {
    let adapter = state.active_adapter().await;
    let res = state.water_change.request_stop(adapter, req.reason).await?;
    Ok(Json(res))
}

pub async fn toggle_auto(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ToggleAutomationRequest>,
) -> AppResult<Json<WaterChangeLiveStatus>> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE system_settings SET auto_water_change_enabled = ?1, updated_at = ?2 WHERE id = 1",
    )
    .bind(if req.enabled { 1 } else { 0 })
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "water_change",
            "success",
            "Status Automatic Water Change Diubah",
            if req.enabled {
                "Pergantian air otomatis diaktifkan."
            } else {
                "Pergantian air otomatis dinonaktifkan."
            },
            true,
        )
        .await;

    let snap = state.water_change.snapshot(&state.pool).await?;
    Ok(Json(snap))
}
