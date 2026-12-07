use crate::app::AppState;
use crate::database::DEFAULT_DEVICE_ID;
use crate::error::AppResult;
use crate::models::SensorRow;
use aquasense_shared::{DeviceMode, SensorHistoryResponse, SensorReading};
use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{Duration, Utc};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    pub period: Option<String>,
}

pub async fn latest(State(state): State<AppState>) -> AppResult<Json<Option<SensorReading>>> {
    let reading = crate::models::get_latest_sensor(&state.pool, DEFAULT_DEVICE_ID).await?;
    Ok(Json(reading))
}

pub async fn history(
    State(state): State<AppState>,
    Query(query): Query<HistoryQuery>,
) -> AppResult<Json<SensorHistoryResponse>> {
    let period = query.period.unwrap_or_else(|| "24h".to_string());
    let cutoff = match period.as_str() {
        "1h" => Utc::now() - Duration::hours(1),
        "6h" => Utc::now() - Duration::hours(6),
        "7d" => Utc::now() - Duration::days(7),
        _ => Utc::now() - Duration::hours(24),
    };

    let rows: Vec<SensorRow> = sqlx::query_as(
        r#"
        SELECT * FROM sensor_readings
        WHERE device_id = ?1 AND recorded_at >= ?2
        ORDER BY recorded_at ASC
        "#,
    )
    .bind(DEFAULT_DEVICE_ID)
    .bind(cutoff.to_rfc3339())
    .fetch_all(&state.pool)
    .await?;

    let mut readings: Vec<SensorReading> = rows.into_iter().map(Into::into).collect();

    // Downsample gracefully to at most 48 points so SVG charts stay crisp & lightweight
    if readings.len() > 48 {
        let step = (readings.len() as f64 / 48.0).ceil() as usize;
        let last = readings.last().cloned();
        let mut sampled: Vec<SensorReading> = readings
            .into_iter()
            .enumerate()
            .filter(|(i, _)| i % step == 0)
            .map(|(_, r)| r)
            .collect();
        if let Some(last_r) = last {
            if sampled.last().map(|r| r.id) != Some(last_r.id) {
                sampled.push(last_r);
            }
        }
        readings = sampled;
    }

    let device = crate::models::get_primary_device(&state.pool).await?;
    Ok(Json(SensorHistoryResponse {
        period,
        is_simulated: device.mode == DeviceMode::Simulation,
        readings,
    }))
}
