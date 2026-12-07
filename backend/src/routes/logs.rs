use crate::app::AppState;
use crate::error::AppResult;
use crate::models::ActivityLogRow;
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
    let date_prefix = q
        .date
        .filter(|s| !s.trim().is_empty())
        .map(|d| format!("{}%", d));

    let rows: Vec<ActivityLogRow> = sqlx::query_as(
        r#"
        SELECT * FROM activity_logs
        WHERE (?1 IS NULL OR category = ?1)
          AND (?2 IS NULL OR status = ?2)
          AND (?3 IS NULL OR created_at LIKE ?3)
        ORDER BY created_at DESC
        LIMIT 120
        "#,
    )
    .bind(category)
    .bind(status)
    .bind(date_prefix)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows.into_iter().map(Into::into).collect()))
}
