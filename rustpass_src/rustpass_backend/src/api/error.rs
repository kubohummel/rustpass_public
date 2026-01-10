use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Database connection error: {0}")]
    DatabaseConnection(#[from] deadpool_postgres::PoolError),

    #[error("Database query error: {0}")]
    DatabaseQuery(#[from] tokio_postgres::Error),

    #[error("Email address error: {0}")]
    EmailAddressError(#[from] lettre::address::AddressError),

    #[error("Email sending error: {0}")]
    EmailSendingError(#[from] lettre::transport::smtp::Error),

    #[error("Email building error: {0}")]
    EmailBuildingError(#[from] lettre::error::Error),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            ApiError::DatabaseConnection(err) => {
                eprintln!("Database connection error: {}", err);
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Database connection failed",
                )
            }
            ApiError::DatabaseQuery(err) => {
                eprintln!("Database query error: {}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Database operation failed",
                )
            }
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.as_str()),
            ApiError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            ApiError::InternalError(msg) => {
                eprintln!("Internal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            }
            ApiError::EmailAddressError(err) => {
                eprintln!("Email address error: {}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Email operation failed")
            }
            ApiError::EmailSendingError(err) => {
                eprintln!("Email sending error: {}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Email operation failed")
            }
            ApiError::EmailBuildingError(err) => {
                eprintln!("Email building error: {}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Email operation failed")
            }
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}
