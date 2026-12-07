use crate::app::AppState;
use crate::database::DEFAULT_DEVICE_ID;
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use aquasense_shared::{AquascapeLayoutResponse, AquascapeObject, SaveAquascapeRequest};
use axum::{extract::State, Json};
use chrono::Utc;
use sqlx::FromRow;

#[derive(Debug, FromRow)]
struct AquascapeRow {
    id: String,
    object_type: String,
    category: String,
    pos_x: f64,
    pos_y: f64,
    scale: f64,
    rotation: f64,
    layer: String,
    flip_x: i64,
    updated_at: String,
}

impl From<AquascapeRow> for AquascapeObject {
    fn from(r: AquascapeRow) -> Self {
        Self {
            id: r.id,
            object_type: r.object_type,
            category: r.category,
            x: r.pos_x,
            y: r.pos_y,
            scale: r.scale,
            rotation: r.rotation,
            layer: r.layer,
            flip_x: r.flip_x != 0,
        }
    }
}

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
    let rows: Vec<AquascapeRow> = sqlx::query_as(
        "SELECT id, object_type, category, pos_x, pos_y, scale, rotation, layer, flip_x, updated_at \
         FROM aquascape_objects WHERE device_id = ?1 ORDER BY sort_order ASC",
    )
    .bind(DEFAULT_DEVICE_ID)
    .fetch_all(&state.pool)
    .await?;

    let updated_at = rows
        .first()
        .map(|r| crate::models::parse_dt(&r.updated_at))
        .unwrap_or_else(Utc::now);

    let objects: Vec<AquascapeObject> = rows.into_iter().map(Into::into).collect();
    Ok(Json(AquascapeLayoutResponse {
        device_id: DEFAULT_DEVICE_ID.to_string(),
        objects,
        updated_at,
    }))
}

pub async fn save_layout(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<SaveAquascapeRequest>,
) -> AppResult<Json<AquascapeLayoutResponse>> {
    validate_aquascape_objects(&req.objects).map_err(AppError::BadRequest)?;
    let now = Utc::now();
    let now_str = now.to_rfc3339();

    let mut tx = state.pool.begin().await?;
    sqlx::query("DELETE FROM aquascape_objects WHERE device_id = ?1")
        .bind(DEFAULT_DEVICE_ID)
        .execute(&mut *tx)
        .await?;

    for (idx, obj) in req.objects.iter().enumerate() {
        sqlx::query(
            r#"
            INSERT INTO aquascape_objects (
                id, device_id, object_type, category, pos_x, pos_y,
                scale, rotation, layer, flip_x, sort_order, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            "#,
        )
        .bind(obj.id.trim())
        .bind(DEFAULT_DEVICE_ID)
        .bind(obj.object_type.trim())
        .bind(obj.category.trim())
        .bind((obj.x * 10000.0).round() / 10000.0)
        .bind((obj.y * 10000.0).round() / 10000.0)
        .bind((obj.scale * 100.0).round() / 100.0)
        .bind((obj.rotation * 10.0).round() / 10.0)
        .bind(obj.layer.trim())
        .bind(if obj.flip_x { 1 } else { 0 })
        .bind(idx as i64)
        .bind(&now_str)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let _ = state
        .notifications
        .record_activity(
            &state.pool,
            DEFAULT_DEVICE_ID,
            "system",
            "success",
            "Tata Letak Aquascape Disimpan",
            &format!(
                "Susunan {} objek dekorasi akuarium berhasil disimpan permanen.",
                req.objects.len()
            ),
            true,
        )
        .await;

    Ok(Json(AquascapeLayoutResponse {
        device_id: DEFAULT_DEVICE_ID.to_string(),
        objects: req.objects,
        updated_at: now,
    }))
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
