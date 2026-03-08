use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Wrong credentials provided")]
    WrongCredentials,

    #[error("Password hash creation failed")]
    PasswordHashCreationError,

    #[error("Redis connection error: {0}")]
    RedisConnectionError(#[from] redis::RedisError),

    #[error("Serialization/Deserialization error: {0}")]
    SerdeError(#[from] serde_json::Error),

    #[error("Database connection error: {0}")]
    DatabaseConnectionError(#[from] deadpool_postgres::PoolError),

    #[error("Database query error: {0}")]
    DatabaseQueryError(#[from] tokio_postgres::Error),

    #[error("Json Web Token error: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),

    #[error("Invalid session ID format: {0}")]
    InvalidSessionId(#[from] uuid::Error),

    #[error("Invalid or expired reset token")]
    InvalidToken,

    #[error("User not found")]
    UserNotFound,

    #[error("Password hashing error: {0}")]
    PasswordHashError(String),

    #[error("Mail sending error: {0}")]
    MailError(String),
}

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match self {
            AuthError::WrongCredentials => StatusCode::UNAUTHORIZED,
            AuthError::JwtError(_) => StatusCode::UNAUTHORIZED,
            AuthError::InvalidToken => StatusCode::BAD_REQUEST,
            AuthError::UserNotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (status, self.to_string()).into_response()
    }
}
