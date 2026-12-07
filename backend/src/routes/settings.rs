use crate::app::AppState;
use crate::automation::safety::validate_settings;
use crate::database::DEFAULT_DEVICE_ID;
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use aquasense_shared::{SystemSettings, UpdateSettingsRequest};
use axum::{extract::State, Json};
use chrono::Utc;

pub async fn get_settings(State(state): State<AppState>) -> AppResult<Json<SystemSettings>> {
    let settings = crate::models::get_settings(&state.pool).await?;
    Ok(Json(settings))
}

pub async fn update_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<UpdateSettingsRequest>,
) -> AppResult<Json<SystemSettings>> {
    validate_settings(&req).map_err(AppError::BadRequest)?;
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        UPDATE system_settings SET
            aquarium_name = ?1,
            aquarium_description = ?2,
            fish_count = ?3,
            timezone = ?4,
            date_format = ?5,
            temp_min = ?6,
            temp_max = ?7,
            ph_min = ?8,
            ph_max = ?9,
            water_level_min = ?10,
            water_level_max = ?11,
            default_feeding_portion = ?12,
            default_feeding_grams = ?13,
            max_feedings_per_day = ?14,
            feeding_cooldown_secs = ?15,
            water_target_level = ?16,
            water_change_percent = ?17,
            water_safety_min = ?18,
            water_safety_max = ?19,
            water_max_duration_secs = ?20,
            auto_feeding_enabled = ?21,
            auto_water_change_enabled = ?22,
            theme = ?23,
            reduce_motion = ?24,
            updated_at = ?25
        WHERE id = 1
        "#,
    )
    .bind(req.aquarium_name.trim())
    .bind(req.aquarium_description.trim())
    .bind(req.fish_count)
    .bind(req.timezone.trim())
    .bind(req.date_format.trim())
    .bind(req.temp_min)
    .bind(req.temp_max)
    .bind(req.ph_min)
    .bind(req.ph_max)
    .bind(req.water_level_min)
    .bind(req.water_level_max)
    .bind(req.default_feeding_portion.trim())
    .bind(req.default_feeding_grams)
    .bind(req.max_feedings_per_day)
    .bind(req.feeding_cooldown_secs)
    .bind(req.water_target_level)
    .bind(req.water_change_percent)
    .bind(req.water_safety_min)
    .bind(req.water_safety_max)
    .bind(req.water_max_duration_secs)
    .bind(if req.auto_feeding_enabled { 1 } else { 0 })
    .bind(if req.auto_water_change_enabled { 1 } else { 0 })
    .bind(req.theme.trim())
    .bind(if req.reduce_motion { 1 } else { 0 })
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "system",
            "success",
            "Pengaturan Sistem Diperbarui",
            &format!(
                "Konfigurasi '{}' dan ambang batas keselamatan berhasil disimpan.",
                req.aquarium_name.trim()
            ),
            true,
        )
        .await;

    let updated = crate::models::get_settings(&state.pool).await?;
    Ok(Json(updated))
}
