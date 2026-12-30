use crate::app::AppState;
use crate::automation::safety::validate_time_hhmm;
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use crate::DEFAULT_DEVICE_ID;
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
    Ok(Json(state.feeding_status().await))
}

pub async fn list_schedules(State(state): State<AppState>) -> Json<Vec<FeedingSchedule>> {
    Json(state.prefs.read().await.schedules.clone())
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

async fn save(
    state: AppState,
    id: Option<String>,
    req: UpsertFeedingScheduleRequest,
) -> AppResult<Json<FeedingSchedule>> {
    validate_feeding_schedule_req(&req)?;
    if req.time_hhmm.len() != 5
        || req
            .days
            .iter()
            .any(|d| !["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"].contains(&d.as_str()))
    {
        return Err(AppError::BadRequest(
            "Hari atau jam jadwal tidak valid.".into(),
        ));
    }
    state
        .prefs
        .update(|p| {
            let mut item = FeedingSchedule {
                id: id.clone().unwrap_or_else(|| Uuid::new_v4().to_string()),
                device_id: DEFAULT_DEVICE_ID.into(),
                label: req.label,
                time_hhmm: req.time_hhmm,
                days: req.days,
                portion_size: req.portion_size,
                portion_grams: req.portion_grams,
                enabled: req.enabled,
                last_triggered_at: None,
            };
            if let Some(id) = id {
                let prev = p
                    .schedules
                    .iter_mut()
                    .find(|s| s.id == id)
                    .ok_or_else(|| AppError::NotFound("Jadwal tidak ditemukan.".into()))?;
                item.last_triggered_at = prev.last_triggered_at;
                *prev = item.clone();
            } else {
                p.schedules.push(item.clone());
            }
            p.schedules.sort_by(|a, b| a.time_hhmm.cmp(&b.time_hhmm));
            Ok(Json(item))
        })
        .await
}

pub async fn create_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<UpsertFeedingScheduleRequest>,
) -> AppResult<Json<FeedingSchedule>> {
    save(state, None, req).await
}
pub async fn update_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertFeedingScheduleRequest>,
) -> AppResult<Json<FeedingSchedule>> {
    save(state, Some(id), req).await
}
pub async fn delete_schedule(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    state
        .prefs
        .update(|p| {
            let len = p.schedules.len();
            p.schedules.retain(|s| s.id != id);
            if p.schedules.len() == len {
                return Err(AppError::NotFound("Jadwal tidak ditemukan.".into()));
            }
            Ok(Json(serde_json::json!({"ok":true})))
        })
        .await
}
pub async fn manual_feed(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ManualFeedRequest>,
) -> AppResult<Json<CommandResponse>> {
    // Finish the single authorized operation even if the client drops its HTTP connection.
    tokio::spawn(async move { state.feed(req, None).await })
        .await
        .map_err(|_| AppError::Internal("Status perintah tidak diketahui.".into()))?
        .map(Json)
}
pub async fn toggle_auto(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ToggleAutomationRequest>,
) -> AppResult<Json<FeedingStatusResponse>> {
    state
        .prefs
        .update(|p| {
            p.settings.auto_feeding_enabled = req.enabled;
            p.settings.updated_at = Utc::now();
            Ok(())
        })
        .await?;
    Ok(Json(state.feeding_status().await))
}
