use crate::{
    app::AppState,
    device::thingspeak::{parse_feed, History},
    error::{AppError, AppResult},
};
use aquasense_shared::{
    chart_readings, chart_window, latest_chart_readings, SensorHistoryResponse, SensorReading,
    SensorSummaryResponse,
};
use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{Duration, Utc};
use futures_util::{stream, StreamExt, TryStreamExt};
use serde::Deserialize;
use std::{collections::HashMap, time::Instant};
use tokio::sync::Mutex;

#[derive(Deserialize)]
pub struct HistoryQuery {
    pub period: Option<String>,
}

#[derive(Default)]
pub struct HistoryCache(Mutex<HashMap<i64, (Instant, Vec<SensorReading>)>>);
impl HistoryCache {
    pub async fn clear(&self) {
        self.0.lock().await.clear();
    }
}

#[derive(Deserialize)]
pub struct SummaryQuery {
    pub period: Option<String>,
}

#[derive(Default)]
pub struct SummaryCache(Mutex<HashMap<String, (Instant, SensorSummaryResponse)>>);
impl SummaryCache {
    pub async fn clear(&self) {
        self.0.lock().await.clear();
    }

    async fn get(&self, period: &str) -> Option<SensorSummaryResponse> {
        let cache = self.0.lock().await;
        cache
            .get(period)
            .filter(|(at, _)| at.elapsed().as_secs() < 60)
            .map(|(_, summary)| summary.clone())
    }

    async fn put(&self, period: &str, summary: SensorSummaryResponse) {
        self.0
            .lock()
            .await
            .insert(period.to_string(), (Instant::now(), summary));
    }
}

pub async fn summary(
    State(state): State<AppState>,
    Query(q): Query<SummaryQuery>,
) -> AppResult<Json<SensorSummaryResponse>> {
    let period = q.period.unwrap_or_else(|| "24h".into());
    let spec = crate::analytics::summary_period(&period)
        .ok_or_else(|| AppError::BadRequest("Periode ringkasan harus 24h, 7d atau 30d.".into()))?;
    if let Some(cached) = state.summary.get(&period).await {
        return Ok(Json(cached));
    }
    let to = Utc::now();
    let from = to - spec.window;
    let mut complete = true;
    let mut rows = Vec::new();
    if let Some(db) = &state.local {
        match db.backfill(&state.thingspeak, from).await {
            Ok(inserted) if inserted > 0 => {
                state.history.clear().await;
                state.summary.clear().await;
            }
            Ok(_) => {}
            Err(e) => {
                tracing::warn!(%e, "Backfill ringkasan gagal, memakai data lokal");
                complete = false;
            }
        }
        match db.readings(from, -1).await {
            Ok(local) => rows = local,
            Err(e) => {
                tracing::warn!(%e, "Ringkasan SQLite tidak dapat dibaca");
                complete = false;
            }
        }
    } else {
        complete = false;
    }
    rows.extend(state.thingspeak.recent().await);
    let response = crate::analytics::summarize(&spec, from, to, rows, complete);
    state.summary.put(&period, response.clone()).await;
    Ok(Json(response))
}

pub async fn latest(State(state): State<AppState>) -> Json<Option<SensorReading>> {
    Json(state.display_sensor().await)
}

pub async fn history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> AppResult<Json<SensorHistoryResponse>> {
    let period = q.period.unwrap_or_else(|| "24h".into());
    let since = match period.as_str() {
        "recent" => chrono::DateTime::UNIX_EPOCH,
        _ => {
            Utc::now()
                - chart_window(&period).ok_or_else(|| {
                    AppError::BadRequest("Periode harus recent, 10m, 1h, 6h, 24h atau 7d.".into())
                })?
        }
    };
    let mut rows = Vec::new();
    let mut covered = false;
    if let Some(db) = &state.local {
        match db
            .readings(since, if period == "recent" { 48 } else { -1 })
            .await
        {
            Ok(local) => {
                rows = local;
                covered = db.covers(since).await.unwrap_or(false);
            }
            Err(e) => tracing::warn!(%e, "Riwayat SQLite tidak dapat dibaca"),
        }
    }
    if !covered {
        match cloud_history(&state, &period, since).await {
            Ok(batch) => rows.extend(batch),
            Err(e) if !rows.is_empty() => tracing::warn!(%e, "Menggunakan riwayat lokal"),
            Err(e) => return Err(e),
        }
    }
    rows.extend(state.thingspeak.recent().await);
    let readings = if period == "recent" {
        latest_chart_readings(rows)
    } else {
        chart_readings(rows, since)
    };
    Ok(Json(SensorHistoryResponse {
        period,
        is_simulated: false,
        readings,
    }))
}

async fn cloud_history(
    state: &AppState,
    period: &str,
    start: chrono::DateTime<Utc>,
) -> AppResult<Vec<SensorReading>> {
    if period == "recent" {
        // Count-based queries still work when the last upload was days ago.
        // Use a separate key from the time windows and never hold the cache
        // lock during this network request.
        let cached = state
            .history
            .0
            .lock()
            .await
            .get(&0)
            .filter(|(time, _)| time.elapsed().as_secs() < 120)
            .map(|(_, rows)| rows.clone());
        let rows = if let Some(rows) = cached {
            rows
        } else {
            let batch = state
                .thingspeak
                .last_entries("60")
                .await
                .map_err(|e| AppError::Upstream(e.to_string()))?;
            let rows: Vec<_> = batch.feeds.iter().filter_map(parse_feed).collect();
            state.archive(&rows).await;
            let rows = latest_chart_readings(rows);
            state
                .history
                .0
                .lock()
                .await
                .insert(0, (Instant::now(), rows.clone()));
            rows
        };
        return Ok(rows);
    }
    let window = chart_window(period).expect("validated chart period");
    let minutes = window.num_minutes();
    let end = Utc::now();
    // Share recently fetched chart points across clients.
    let mut cache = state.history.0.lock().await;
    if cache
        .get(&minutes)
        .is_none_or(|(at, _)| at.elapsed().as_secs() >= 120)
    {
        // Each 24h slice fits below the 8,000 entry limit at a 15s upload interval.
        let batches: Vec<Vec<SensorReading>> = stream::iter(0..((minutes + 1439) / 1440))
            .map(|i| {
                let from = start + Duration::days(i);
                let to = (from + Duration::days(1)).min(end);
                let adapter = state.thingspeak.clone();
                async move {
                    use crate::local_db::wib;
                    let data = adapter
                        .history(&wib(from), &wib(to), false)
                        .await
                        .map_err(|e| AppError::Upstream(e.to_string()))?;
                    let history: History = serde_json::from_slice(&data).map_err(|_| {
                        AppError::Upstream("Riwayat ThingSpeak tidak valid.".into())
                    })?;
                    Ok::<_, AppError>(history.feeds.iter().filter_map(parse_feed).collect())
                }
            })
            .buffered(3)
            .try_collect()
            .await?;
        let rows: Vec<_> = batches.into_iter().flatten().collect();
        state.archive(&rows).await;
        cache.insert(minutes, (Instant::now(), chart_readings(rows, start)));
    }
    Ok(cache[&minutes].1.clone())
}
