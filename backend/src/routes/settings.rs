use crate::app::AppState;
use crate::automation::safety::validate_settings;
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use aquasense_shared::{SystemSettings, UpdateSettingsRequest};
use axum::{extract::State, Json};
use chrono::Utc;

pub async fn get_settings(State(state): State<AppState>) -> AppResult<Json<SystemSettings>> {
    let settings = state.prefs.read().await.settings.clone();
    Ok(Json(settings))
}

pub async fn update_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<UpdateSettingsRequest>,
) -> AppResult<Json<SystemSettings>> {
    validate_settings(&req).map_err(AppError::BadRequest)?;
    let saved = state
        .prefs
        .update(|prefs| {
            prefs.settings = SystemSettings {
                aquarium_name: req.aquarium_name,
                aquarium_description: req.aquarium_description,
                fish_count: req.fish_count,
                timezone: req.timezone,
                date_format: req.date_format,
                temp_min: req.temp_min,
                temp_max: req.temp_max,
                ph_min: req.ph_min,
                ph_max: req.ph_max,
                water_level_min: req.water_level_min,
                water_level_max: req.water_level_max,
                default_feeding_portion: req.default_feeding_portion,
                default_feeding_grams: req.default_feeding_grams,
                max_feedings_per_day: req.max_feedings_per_day,
                feeding_cooldown_secs: req.feeding_cooldown_secs.max(16),
                water_target_level: req.water_target_level,
                water_change_percent: req.water_change_percent,
                water_safety_min: req.water_safety_min,
                water_safety_max: req.water_safety_max,
                water_max_duration_secs: req.water_max_duration_secs,
                auto_feeding_enabled: req.auto_feeding_enabled,
                auto_water_change_enabled: false,
                theme: req.theme,
                reduce_motion: req.reduce_motion,
                updated_at: Utc::now(),
            };
            Ok(prefs.settings.clone())
        })
        .await?;
    Ok(Json(saved))
}
