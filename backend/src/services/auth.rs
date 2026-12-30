use crate::{
    app::AppState,
    error::{AppError, AppResult},
};
use aquasense_shared::{LoginResponse, UserProfile};
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use chrono::{Duration, Utc};
use uuid::Uuid;

fn profile(state: &AppState) -> UserProfile {
    UserProfile {
        id: "owner".into(),
        username: state.config.demo_username.clone(),
        display_name: "Pengelola Akuarium".into(),
        email: String::new(),
        role: "owner".into(),
    }
}

pub async fn authenticate_user(
    state: &AppState,
    username: &str,
    password: &str,
    ttl: i64,
) -> AppResult<LoginResponse> {
    if username.trim() != state.config.demo_username
        || password.is_empty()
        || password != state.config.demo_password
    {
        return Err(AppError::Unauthorized(
            "Username atau kata sandi salah.".into(),
        ));
    }
    let mut rt = state.runtime.write().await;
    let now = Utc::now();
    rt.sessions.retain(|_, t| *t > now);
    let token = Uuid::new_v4().to_string();
    let expires_at = now + Duration::hours(ttl.clamp(1, 8760));
    rt.sessions.insert(token.clone(), expires_at);
    Ok(LoginResponse {
        token,
        expires_at,
        user: profile(state),
    })
}

pub async fn validate_session_token(
    state: &AppState,
    token: &str,
) -> AppResult<Option<UserProfile>> {
    Ok(state
        .runtime
        .read()
        .await
        .sessions
        .get(token)
        .filter(|t| **t > Utc::now())
        .map(|_| profile(state)))
}

pub async fn revoke_session(state: &AppState, token: &str) -> AppResult<()> {
    state.runtime.write().await.sessions.remove(token);
    Ok(())
}

/// Extractor autentikasi wajib untuk semua endpoint kontrol & mutasi sistem.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct AuthUser(pub UserProfile);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                AppError::Unauthorized(
                    "Token autentikasi diperlukan untuk mengubah status atau mengontrol sistem."
                        .to_string(),
                )
            })?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                AppError::Unauthorized("Format header Authorization tidak valid.".to_string())
            })?;

        let user = validate_session_token(state, token).await?.ok_or_else(|| {
            AppError::Unauthorized(
                "Sesi tidak valid atau telah kedaluwarsa. Silakan login kembali.".to_string(),
            )
        })?;

        if user.role != "owner" && user.role != "admin" {
            return Err(AppError::Forbidden(
                "Akun Anda tidak memiliki otorisasi kontrol perangkat.".to_string(),
            ));
        }

        Ok(AuthUser(user))
    }
}
