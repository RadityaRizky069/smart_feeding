use crate::app::AppState;
use crate::device::thingspeak::{parse_feed, History};
use crate::error::{AppError, AppResult};
use crate::services::auth::AuthUser;
use axum::{
    extract::{Query, State},
    http::header,
    response::IntoResponse,
    Json,
};
use chrono::{NaiveDate, NaiveDateTime};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct Range {
    start: String,
    end: String,
}

impl Range {
    fn bounds(&self) -> AppResult<(String, String)> {
        fn parse(s: &str, end: bool) -> AppResult<NaiveDateTime> {
            let time = s.replace('T', " ");
            NaiveDateTime::parse_from_str(&time, "%Y-%m-%d %H:%M:%S")
                .ok()
                .or_else(|| {
                    let day = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()?;
                    if end {
                        day.and_hms_opt(23, 59, 59)
                    } else {
                        day.and_hms_opt(0, 0, 0)
                    }
                })
                .ok_or_else(|| {
                    AppError::BadRequest(
                        "Gunakan YYYY-MM-DD atau YYYY-MM-DD HH:MM:SS (WIB).".into(),
                    )
                })
        }
        let start = parse(&self.start, false)?;
        let end = parse(&self.end, true)?;
        if start > end {
            return Err(AppError::BadRequest(
                "Tanggal awal melewati tanggal akhir.".into(),
            ));
        }
        Ok((start.to_string(), end.to_string()))
    }
}

pub async fn sync(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(range): Query<Range>,
) -> AppResult<Json<Value>> {
    let (start, end) = range.bounds()?;
    let bytes = state
        .thingspeak
        .history(&start, &end, false)
        .await
        .map_err(|e| AppError::Upstream(e.to_string()))?;
    let history: History = serde_json::from_slice(&bytes)
        .map_err(|_| AppError::Upstream("Riwayat ThingSpeak tidak valid.".into()))?;
    let readings: Vec<_> = history.feeds.iter().filter_map(parse_feed).collect();
    let saved = state
        .local
        .as_ref()
        .ok_or_else(|| AppError::Internal("SQLite tidak tersedia".into()))?
        .save(&readings, None)
        .await
        .map_err(|e| {
            tracing::error!(%e, "Gagal menyimpan riwayat");
            AppError::Internal("Riwayat tidak dapat disimpan ke SQLite".into())
        })?;
    state.history.clear().await;
    state.summary.clear().await;
    Ok(Json(
        json!({"received":history.feeds.len(),"saved":saved,"readings":readings,
        "at_limit":history.feeds.len()>=8000}),
    ))
}

pub async fn csv(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(range): Query<Range>,
) -> AppResult<impl IntoResponse> {
    let (start, end) = range.bounds()?;
    let bytes = state
        .thingspeak
        .history(&start, &end, true)
        .await
        .map_err(|e| AppError::Upstream(e.to_string()))?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=thingspeak.csv",
            ),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        bytes,
    ))
}
