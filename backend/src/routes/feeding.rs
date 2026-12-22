use crate::app::AppState;
use crate::automation::safety::validate_time_hhmm;
use crate::database::DEFAULT_DEVICE_ID;
use crate::error::{AppError, AppResult};
use crate::models::FeedingScheduleRow;
use crate::services::auth::AuthUser;
use aquasense_shared::{
    CommandResponse, FeedingSchedule, FeedingStatusResponse, ManualFeedRequest,
    ToggleAutomationRequest, UpsertFeedingScheduleRequest,
};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use uuid::Uuid;

pub async fn status(State(state): State<AppState>) -> AppResult<Json<FeedingStatusResponse>> {
    let s = state.feeding.status(&state.pool).await?;
    Ok(Json(s))
}

pub async fn list_schedules(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<FeedingSchedule>>> {
    let rows: Vec<FeedingScheduleRow> =
        sqlx::query_as("SELECT * FROM feeding_schedules ORDER BY time_hhmm ASC")
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

fn validate_feeding_schedule_req(req: &UpsertFeedingScheduleRequest) -> AppResult<()> {
    if req.label.trim().is_empty() || req.label.len() > 60 {
        return Err(AppError::BadRequest(
            "Nama jadwal harus diisi (maks 60 karakter).".to_string(),
        ));
    }
    validate_time_hhmm(&req.time_hhmm).map_err(AppError::BadRequest)?;
    if req.portion_grams <= 0.0 || req.portion_grams > 50.0 {
        return Err(AppError::BadRequest(
            "Ukuran porsi harus antara 0.1 g – 50.0 g.".to_string(),
        ));
    }
    Ok(())
}

pub async fn create_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<UpsertFeedingScheduleRequest>,
) -> AppResult<Json<FeedingSchedule>> {
    validate_feeding_schedule_req(&req)?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let days_csv = if req.days.is_empty() {
        "Sen,Sel,Rab,Kam,Jum,Sab,Min".to_string()
    } else {
        req.days.join(",")
    };

    sqlx::query(
        r#"
        INSERT INTO feeding_schedules (
            id, device_id, label, time_hhmm, days_csv, portion_size, portion_grams,
            enabled, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
        "#,
    )
    .bind(&id)
    .bind(DEFAULT_DEVICE_ID)
    .bind(req.label.trim())
    .bind(&req.time_hhmm)
    .bind(&days_csv)
    .bind(&req.portion_size)
    .bind(req.portion_grams)
    .bind(if req.enabled { 1 } else { 0 })
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let row: FeedingScheduleRow = sqlx::query_as("SELECT * FROM feeding_schedules WHERE id = ?1")
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "feeding",
            "success",
            "Jadwal Pakan Ditambahkan",
            &format!(
                "Jadwal '{}' pukul {} ({:.1} g) berhasil disimpan.",
                req.label, req.time_hhmm, req.portion_grams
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
    Json(req): Json<UpsertFeedingScheduleRequest>,
) -> AppResult<Json<FeedingSchedule>> {
    validate_feeding_schedule_req(&req)?;
    let now = Utc::now().to_rfc3339();
    let days_csv = if req.days.is_empty() {
        "Sen,Sel,Rab,Kam,Jum,Sab,Min".to_string()
    } else {
        req.days.join(",")
    };

    let result = sqlx::query(
        r#"
        UPDATE feeding_schedules
        SET label = ?1, time_hhmm = ?2, days_csv = ?3, portion_size = ?4,
            portion_grams = ?5, enabled = ?6, updated_at = ?7
        WHERE id = ?8
        "#,
    )
    .bind(req.label.trim())
    .bind(&req.time_hhmm)
    .bind(&days_csv)
    .bind(&req.portion_size)
    .bind(req.portion_grams)
    .bind(if req.enabled { 1 } else { 0 })
    .bind(&now)
    .bind(&id)
    .execute(&state.pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Jadwal pemberian pakan tidak ditemukan.".to_string(),
        ));
    }

    let row: FeedingScheduleRow = sqlx::query_as("SELECT * FROM feeding_schedules WHERE id = ?1")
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
    let result = sqlx::query("DELETE FROM feeding_schedules WHERE id = ?1")
        .bind(&id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Jadwal pemberian pakan tidak ditemukan.".to_string(),
        ));
    }

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "feeding",
            "success",
            "Jadwal Pakan Dihapus",
            &format!("Jadwal pakan ID {} dihapus dari sistem.", id),
            true,
        )
        .await;

    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn manual_feed(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ManualFeedRequest>,
) -> AppResult<Json<CommandResponse>> {
    // Serialisasi dengan start water change agar pengecekan status silang
    // dan eksekusi perintah tidak bisa disusupi perintah lain (TOCTOU).
    let _gate = state.automation_gate.lock().await;
    let adapter = state.active_adapter().await;
    let wc_state = state.water_change.current_state().await;

    let res = state
        .feeding
        .trigger_feeding(
            &state.pool,
            adapter,
            state.simulator.clone(),
            state.ws_hub.clone(),
            state.notifications.clone(),
            wc_state,
            req.command_id,
            req.portion_size,
            req.portion_grams,
            "Manual",
        )
        .await?;

    Ok(Json(res))
}

pub async fn toggle_auto(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ToggleAutomationRequest>,
) -> AppResult<Json<FeedingStatusResponse>> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE system_settings SET auto_feeding_enabled = ?1, updated_at = ?2 WHERE id = 1",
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
            "feeding",
            "success",
            "Status Automatic Feeding Diubah",
            if req.enabled {
                "Pemberian pakan otomatis diaktifkan."
            } else {
                "Pemberian pakan otomatis dinonaktifkan."
            },
            true,
        )
        .await;

    let s = state.feeding.status(&state.pool).await?;
    Ok(Json(s))
}
