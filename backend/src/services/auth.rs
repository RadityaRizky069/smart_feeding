use crate::app::AppState;
use crate::error::{AppError, AppResult};
use aquasense_shared::{LoginResponse, UserProfile};
use axum::extract::FromRequestParts;
use axum::http::{header, request::Parts};
use chrono::{Duration, Utc};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

pub fn hash_password(password: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b":aquasense:v1:");
    hasher.update(password.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn verify_password(password: &str, salt: &str, expected_hash: &str) -> bool {
    let computed = hash_password(password, salt);
    // Constant-time style comparison
    if computed.len() != expected_hash.len() {
        return false;
    }
    computed
        .bytes()
        .zip(expected_hash.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

#[derive(Debug, FromRow)]
struct UserRow {
    id: String,
    username: String,
    display_name: String,
    email: String,
    role: String,
    password_hash: String,
    password_salt: String,
}

pub async fn authenticate_user(
    pool: &SqlitePool,
    username: &str,
    password: &str,
    ttl_hours: i64,
) -> AppResult<LoginResponse> {
    let username = username.trim();
    if username.is_empty() || password.is_empty() {
        return Err(AppError::BadRequest(
            "Username dan password wajib diisi.".to_string(),
        ));
    }

    let user: Option<UserRow> = sqlx::query_as("SELECT * FROM users WHERE username = ?1")
        .bind(username)
        .fetch_optional(pool)
        .await?;

    let user = user
        .ok_or_else(|| AppError::Unauthorized("Username atau password tidak valid.".to_string()))?;

    if !verify_password(password, &user.password_salt, &user.password_hash) {
        return Err(AppError::Unauthorized(
            "Username atau password tidak valid.".to_string(),
        ));
    }

    let token = format!("aq_{}_{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let now = Utc::now();
    let expires_at = now + Duration::hours(ttl_hours.max(1));

    sqlx::query(
        "INSERT INTO sessions (token, user_id, expires_at, created_at) VALUES (?1, ?2, ?3, ?4)",
    )
    .bind(&token)
    .bind(&user.id)
    .bind(expires_at.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(pool)
    .await?;

    Ok(LoginResponse {
        token,
        expires_at,
        user: UserProfile {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            email: user.email,
            role: user.role,
        },
    })
}

pub async fn validate_session_token(
    pool: &SqlitePool,
    token: &str,
) -> AppResult<Option<UserProfile>> {
    #[derive(FromRow)]
    struct SessionUserRow {
        id: String,
        username: String,
        display_name: String,
        email: String,
        role: String,
        expires_at: String,
    }

    let row: Option<SessionUserRow> = sqlx::query_as(
        r#"
        SELECT u.id, u.username, u.display_name, u.email, u.role, s.expires_at
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token = ?1
        "#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };

    let expires_at = crate::models::parse_dt(&row.expires_at);
    if expires_at <= Utc::now() {
        let _ = sqlx::query("DELETE FROM sessions WHERE token = ?1")
            .bind(token)
            .execute(pool)
            .await;
        return Ok(None);
    }

    Ok(Some(UserProfile {
        id: row.id,
        username: row.username,
        display_name: row.display_name,
        email: row.email,
        role: row.role,
    }))
}

pub async fn revoke_session(pool: &SqlitePool, token: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM sessions WHERE token = ?1")
        .bind(token)
        .execute(pool)
        .await?;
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

        let user = validate_session_token(&state.pool, token)
            .await?
            .ok_or_else(|| {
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
