use crate::api::errors::admin_error::admin_error;
use crate::api::errors::client_error::client_error;
use crate::api::errors::group_error::group_error;
use crate::api::errors::user_error::user_error;
use crate::domain::errors::admin_error::AdminError;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::errors::client_error::ClientError;
use crate::domain::errors::group_error::GroupError;
use crate::domain::errors::user_error::UserError;
use crate::infrastructure::error::redis::RedisError;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Error, ToSchema)]
pub enum ApiError {
    #[error("Database connection error: {0}")]
    #[schema(value_type = String)]
    DatabaseConnection(#[from] deadpool_postgres::PoolError),

    #[error("Database query error: {0}")]
    #[schema(value_type = String)]
    DatabaseQuery(#[from] tokio_postgres::Error),

    #[error("Email address error: {0}")]
    #[schema(value_type = String)]
    EmailAddressError(#[from] lettre::address::AddressError),

    #[error("Email sending error: {0}")]
    #[schema(value_type = String)]
    EmailSendingError(#[from] lettre::transport::smtp::Error),

    #[error("Email building error: {0}")]
    #[schema(value_type = String)]
    EmailBuildingError(#[from] lettre::error::Error),

    #[error("Resource not found: {0}")]
    #[schema(value_type = String)]
    NotFound(String),

    #[error("Login error: {0}")]
    #[schema(value_type = String)]
    LoginError(#[from] AuthError),

    #[error("Redis error: {0}")]
    #[schema(value_type = String)]
    RedisError(#[from] RedisError),

    #[error("Serialization/Deserialization error: {0}")]
    #[schema(value_type = String)]
    SerdeError(#[from] serde_json::Error),

    #[error("Register user error: {0}")]
    #[schema(value_type = String)]
    UserError(#[from] UserError),

    #[error("Other error: {0}")]
    #[schema(value_type = String)]
    GroupError(#[from] GroupError),

    #[error("Client error: {0}")]
    #[schema(value_type = String)]
    ClientError(#[from] ClientError),

    #[error("Forbidden")]
    Forbidden,

    #[error("Conflict: {0}")]
    #[schema(value_type = String)]
    ConflictError(String),

    #[schema(value_type = String)]
    #[error("Admin error: {0}")]
    AdminError(#[from] AdminError),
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
            ApiError::LoginError(err) => match err {
                AuthError::InvalidSessionId(_) => {
                    (StatusCode::INTERNAL_SERVER_ERROR, "Invalid session format")
                }
                AuthError::WrongCredentials => (StatusCode::UNAUTHORIZED, "Invalid credentials"),
                _ => {
                    
                    (StatusCode::INTERNAL_SERVER_ERROR, "Auth failed")},
            },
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
            ApiError::RedisError(err) => {
                eprintln!("Redis error: {}", err);
                (StatusCode::SERVICE_UNAVAILABLE, "Redis error")
            }
            ApiError::SerdeError(err) => {
                eprintln!("Serialization/Deserialization error: {}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Data serialization/deserialization failed",
                )
            }
            ApiError::UserError(err) => {
                eprintln!("Register user error: {}", err);
                user_error(err)
            }
            ApiError::GroupError(err) => {
                eprintln!("Group error: {}", err);
                group_error(err)
            }
            ApiError::ClientError(err) => {
                eprintln!("Client error: {}", err);
                client_error(err)
            }
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "Forbidden"),
            ApiError::ConflictError(msg) => (StatusCode::CONFLICT, msg.as_str()),
            ApiError::AdminError(err) => {
                eprintln!("Admin error: {}", err);
                admin_error(err)
            }
        };
        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}
