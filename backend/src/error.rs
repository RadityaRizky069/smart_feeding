use aquasense_shared::ApiErrorBody;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Permintaan tidak valid: {0}")]
    BadRequest(String),

    #[error("Autentikasi diperlukan: {0}")]
    Unauthorized(String),

    #[error("Akses ditolak: {0}")]
    Forbidden(String),

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),

    #[error("Konflik perintah atau status: {0}")]
    Conflict(String),

    #[error("Validasi keselamatan gagal: {0}")]
    SafetyViolation(String),

    #[error("{0}")]
    Upstream(String),

    #[error("{0}")]
    RateLimited(String),

    #[error("Kesalahan internal server: {0}")]
    Internal(String),
}

impl AppError {
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            AppError::BadRequest(_) => (StatusCode::BAD_REQUEST, "BAD_REQUEST"),
            AppError::Unauthorized(_) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            AppError::Forbidden(_) => (StatusCode::FORBIDDEN, "FORBIDDEN"),
            AppError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            AppError::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),
            AppError::SafetyViolation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "SAFETY_VIOLATION"),
            AppError::Upstream(_) => (StatusCode::BAD_GATEWAY, "THINGSPEAK_ERROR"),
            AppError::RateLimited(_) => (StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED"),
            AppError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        if status.is_server_error() {
            tracing::error!(error = %self, code = code, "Backend error");
        } else {
            tracing::warn!(error = %self, code = code, "Client or validation error");
        }
        let body = ApiErrorBody {
            error: self.to_string(),
            code: code.to_string(),
        };
        (status, Json(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
