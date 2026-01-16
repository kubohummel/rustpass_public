use crate::domain::errors::register_user_error::RegisterUserError;
use axum::http::StatusCode;

pub fn register_user_error(err: &RegisterUserError) -> (StatusCode, &'static str) {
    match err {
        RegisterUserError::RealmNotFound => (StatusCode::NOT_FOUND, "The realm was not found"),
        RegisterUserError::RegistrationNotValid => (
            StatusCode::BAD_REQUEST,
            "The user registration is not valid",
        ),
        RegisterUserError::RedisConnectionError(err) => {
            eprintln!("Redis connection error: {}", err);
            (StatusCode::SERVICE_UNAVAILABLE, "Redis connection failed")
        }
        RegisterUserError::SerdeError(err) => {
            eprintln!("Serialization error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Data serialization failed",
            )
        }
        RegisterUserError::DatabaseConnectionError(err) => {
            eprintln!("Database connection error: {}", err);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Database connection failed",
            )
        }
        RegisterUserError::DatabaseQueryError(err) => {
            eprintln!("Database query error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database operation failed",
            )
        }
        RegisterUserError::HashError(err) => {
            eprintln!("Password hashing error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Password processing failed",
            )
        }
    }
}
