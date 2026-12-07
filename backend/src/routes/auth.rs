use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::services::auth::{authenticate_user, revoke_session, validate_session_token};
use aquasense_shared::{AuthStatusResponse, LoginRequest, LoginResponse};
use axum::{
    extract::State,
    http::{header, HeaderMap},
    Json,
};

pub async fn status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<AuthStatusResponse>> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(str::trim);

    let user = match token {
        Some(t) if !t.is_empty() => validate_session_token(&state.pool, t).await?,
        _ => None,
    };

    Ok(Json(AuthStatusResponse {
        authenticated: user.is_some(),
        demo_auth_enabled: state.config.demo_auth_enabled,
        user,
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let res = authenticate_user(
        &state.pool,
        &req.username,
        &req.password,
        state.config.session_ttl_hours,
    )
    .await?;
    Ok(Json(res))
}

pub async fn demo_login(State(state): State<AppState>) -> AppResult<Json<LoginResponse>> {
    if !state.config.demo_auth_enabled {
        return Err(AppError::Forbidden(
            "Login demo dinonaktifkan pada konfigurasi server ini.".to_string(),
        ));
    }
    let res = authenticate_user(
        &state.pool,
        &state.config.demo_username,
        &state.config.demo_password,
        state.config.session_ttl_hours,
    )
    .await?;
    Ok(Json(res))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<serde_json::Value>> {
    if let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(str::trim)
    {
        revoke_session(&state.pool, token).await?;
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}
