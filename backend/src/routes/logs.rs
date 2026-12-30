use crate::app::AppState;
use crate::error::AppResult;
use aquasense_shared::ActivityLogItem;
use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub category: Option<String>,
    pub status: Option<String>,
    pub date: Option<String>,
}

pub async fn list_logs(
    State(state): State<AppState>,
    Query(q): Query<LogsQuery>,
) -> AppResult<Json<Vec<ActivityLogItem>>> {
    let category = q.category.filter(|s| !s.trim().is_empty() && s != "all");
    let status = q.status.filter(|s| !s.trim().is_empty() && s != "all");
    let date = q.date.filter(|s| !s.trim().is_empty());
    let rt = state.runtime.read().await;
    Ok(Json(
        rt.logs
            .iter()
            .filter(|l| {
                category.as_ref().is_none_or(|c| c == &l.category)
                    && status.as_ref().is_none_or(|s| s == &l.status)
                    && date.as_ref().is_none_or(|d| {
                        (l.created_at + chrono::Duration::hours(7))
                            .to_rfc3339()
                            .starts_with(d.as_str())
                    })
            })
            .cloned()
            .collect(),
    ))
}
