use crate::domain::errors::user_error::UserError;
use axum::http::StatusCode;

pub fn user_error(err: &UserError) -> (StatusCode, &'static str) {
    match err {
        UserError::RealmNotFound => (StatusCode::NOT_FOUND, "The realm was not found"),
        UserError::RegistrationNotValid => (
            StatusCode::BAD_REQUEST,
            "The user registration is not valid",
        ),
        UserError::RedisConnectionError(err) => {
            eprintln!("Redis connection error: {}", err);
            (StatusCode::SERVICE_UNAVAILABLE, "Redis connection failed")
        }
        UserError::SerdeError(err) => {
            eprintln!("Serialization error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Data serialization failed",
            )
        }
        UserError::DatabaseConnectionError(err) => {
            eprintln!("Database connection error: {}", err);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Database connection failed",
            )
        }
        UserError::DatabaseQueryError(err) => {
            eprintln!("Database query error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database operation failed",
            )
        }
        UserError::HashError(err) => {
            eprintln!("Password hashing error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Password processing failed",
            )
        }
        UserError::UserAlreadyExists => (
            StatusCode::CONFLICT,
            "A user with the given identifier already exists",
        ),
        UserError::MailError(err) => {
            eprintln!("Mail sending error: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to send email")
        }
        UserError::UserNotFound => (StatusCode::NOT_FOUND, "The user was not found"),
        UserError::RedisError(err) => {
            eprintln!("Redis error: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, "Redis operation failed")
        }
    }
}
