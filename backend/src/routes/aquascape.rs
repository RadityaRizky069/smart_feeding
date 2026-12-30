use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use crate::DEFAULT_DEVICE_ID;
use aquasense_shared::{AquascapeLayoutResponse, AquascapeObject, SaveAquascapeRequest};
use axum::{extract::State, Json};
use chrono::Utc;
pub fn validate_aquascape_objects(objects: &[AquascapeObject]) -> Result<(), String> {
    if objects.len() > 64 {
        return Err(
            "Maksimal 64 dekorasi dapat disimpan dalam satu tata letak akuarium.".to_string(),
        );
    }
    for obj in objects {
        if obj.id.trim().is_empty() || obj.id.len() > 80 {
            return Err("ID objek dekorasi tidak valid.".to_string());
        }
        if obj.object_type.trim().is_empty() || obj.object_type.len() > 60 {
            return Err("Tipe objek dekorasi tidak valid.".to_string());
        }
        if !matches!(
            obj.category.as_str(),
            "rocks" | "coral" | "driftwood" | "plants" | "decorations"
        ) {
            return Err(format!(
                "Kategori dekorasi '{}' tidak dikenal.",
                obj.category
            ));
        }
        if !matches!(
            obj.layer.as_str(),
            "background" | "midground" | "foreground"
        ) {
            return Err(format!("Lapisan kedalaman '{}' tidak valid.", obj.layer));
        }
        if !obj.x.is_finite()
            || !obj.y.is_finite()
            || obj.x < 0.03
            || obj.x > 0.97
            || obj.y < 0.14
            || obj.y > 0.96
        {
            return Err("Posisi objek dekorasi berada di luar batas akuarium.".to_string());
        }
        if !obj.scale.is_finite() || obj.scale < 0.35 || obj.scale > 2.4 {
            return Err("Skala objek harus berada di antara 0.35 hingga 2.4.".to_string());
        }
        if !obj.rotation.is_finite() || obj.rotation < -360.0 || obj.rotation > 360.0 {
            return Err("Rotasi objek harus berada di antara -360° hingga 360°.".to_string());
        }
    }
    Ok(())
}

pub async fn get_layout(State(state): State<AppState>) -> AppResult<Json<AquascapeLayoutResponse>> {
    Ok(Json(state.prefs.read().await.layout.clone()))
}

pub async fn save_layout(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<SaveAquascapeRequest>,
) -> AppResult<Json<AquascapeLayoutResponse>> {
    validate_aquascape_objects(&req.objects).map_err(AppError::BadRequest)?;
    let saved = state
        .prefs
        .update(|prefs| {
            prefs.layout = AquascapeLayoutResponse {
                device_id: DEFAULT_DEVICE_ID.into(),
                objects: req.objects,
                updated_at: Utc::now(),
            };
            Ok(prefs.layout.clone())
        })
        .await?;
    Ok(Json(saved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aquascape_validation_accepts_valid_and_rejects_out_of_bounds() {
        let valid = vec![AquascapeObject {
            id: "obj-1".to_string(),
            object_type: "seiryu_rock".to_string(),
            category: "rocks".to_string(),
            x: 0.24,
            y: 0.78,
            scale: 1.0,
            rotation: -12.0,
            layer: "midground".to_string(),
            flip_x: false,
        }];
        assert!(validate_aquascape_objects(&valid).is_ok());

        let mut invalid = valid.clone();
        invalid[0].x = 1.2;
        assert!(validate_aquascape_objects(&invalid).is_err());

        let mut bad_scale = valid.clone();
        bad_scale[0].scale = 5.0;
        assert!(validate_aquascape_objects(&bad_scale).is_err());
    }
}
