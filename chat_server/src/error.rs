use axum::{Json, response::IntoResponse};
use thiserror::Error;


#[derive(Error, Debug)]
pub enum AppError {
    #[error("sqlx error: {0}")]
    SqlxError(#[from] sqlx::Error),
    #[error("jwt error: {0}")]
    JwtError(#[from] jwt_simple::Error),
    #[error("password error: {0}")]
    PasswordError(#[from] argon2::password_hash::Error),
    #[error("user error: {0}")]
    UserError(String),
    #[error("chat error: {0}")]
    ChatError(String),
    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    CreateMessageError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            AppError::SqlxError(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            AppError::JwtError(_) => axum::http::StatusCode::BAD_REQUEST,
            AppError::PasswordError(_) => axum::http::StatusCode::BAD_REQUEST,
            AppError::UserError(_) => axum::http::StatusCode::CONFLICT,
            AppError::ChatError(_) => axum::http::StatusCode::CONFLICT,
            AppError::IOError(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            AppError::NotFound(_) => axum::http::StatusCode::NOT_FOUND,
            AppError::CreateMessageError(_) => axum::http::StatusCode::BAD_REQUEST,
        };
        (status, Json(serde_json::json!({"error": self.to_string()})) ).into_response()
    }
}