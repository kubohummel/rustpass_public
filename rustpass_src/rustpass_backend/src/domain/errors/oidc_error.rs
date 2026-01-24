use thiserror::Error;

#[derive(Debug, Error)]
pub enum OidcError {
    #[error("Invalid OIDC request: {0}")]
    InvalidRequest(String),

    #[error("Unauthorized client")]
    UnauthorizedClient,

    #[error("Unspupported grant type")]
    UnsupportedGrantType,

    #[error("Server error")]
    ServerError,

    #[error("Invalid grant")]
    InvalidGrant,

    #[error("Json Web Token error: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),
    #[error("Session not found")]
    SessionNotFound,

    #[error("Invalid or expired MFA code")]
    InvalidCode,

    #[error("Internal server error")]
    InternalServerError,

    #[error("Database error: {0}")]
    DatabaseError(#[from] tokio_postgres::Error),

    #[error("Redis error: {0}")]
    RedisError(#[from] crate::infrastructure::error::redis::RedisError),

    #[error("Redis command error: {0}")]
    RedisCommandError(#[from] redis::RedisError),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("database connection error: {0}")]
    DatabaseConnectionError(#[from] deadpool_postgres::PoolError),
}

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for OidcError {
    fn into_response(self) -> Response {
        let status = match self {
            OidcError::InvalidRequest(error) => (
                StatusCode::BAD_REQUEST,
                format!("Invalid OIDC request: {error}"),
            ),

            OidcError::UnauthorizedClient => {
                (StatusCode::UNAUTHORIZED, "Unauthorized client".to_string())
            }
            OidcError::SessionNotFound => {
                (StatusCode::UNAUTHORIZED, "Session not found".to_string())
            }
            OidcError::InvalidCode => (
                StatusCode::UNAUTHORIZED,
                "Invalid or expired MFA code".to_string(),
            ),
            OidcError::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
            ),
            _ => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
        };

        status.into_response()
    }
}
