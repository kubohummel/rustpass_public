use crate::domain::errors::mail_error::MailError;
use crate::infrastructure::error::redis::RedisError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("Redis connection error: {0}")]
    RedisConnectionError(#[from] redis::RedisError),

    #[error("Serialization/Deserialization error: {0}")]
    SerdeError(#[from] serde_json::Error),

    #[error("Database connection error: {0}")]
    DatabaseConnectionError(#[from] deadpool_postgres::PoolError),

    #[error("Database query error: {0}")]
    DatabaseQueryError(#[from] tokio_postgres::Error),

    #[error("User registration is not valid")]
    RegistrationNotValid,

    #[error("Password hashing error: {0}")]
    HashError(argon2::password_hash::Error),

    #[error("Realm not found")]
    RealmNotFound,

    #[error("User already exists")]
    UserAlreadyExists,

    #[error("Mail error: {0}")]
    MailError(#[from] MailError),

    #[error("User not found")]
    UserNotFound,

    #[error("Invite not found")]
    RedisError(#[from] RedisError),
}

impl From<argon2::password_hash::Error> for UserError {
    fn from(err: argon2::password_hash::Error) -> Self {
        UserError::HashError(err)
    }
}
