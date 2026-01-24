use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AdminError {
    #[error("admin not found: {0}")]
    AdminNotFound(Uuid),

    #[error("admin already exists")]
    AdminAlreadyExists,

    #[error("realm not found")]
    RealmNotFound,

    #[error("database query error: {0}")]
    DatabaseQueryError(#[from] tokio_postgres::Error),

    #[error("database connection error: {0}")]
    DatabaseConnectionError(#[from] deadpool_postgres::PoolError),

    #[error("Redis connection error: {0}")]
    RedisConnectionError(#[from] redis::RedisError),

    #[error("Serialization/Deserialization error: {0}")]
    SerdeError(#[from] serde_json::Error),

    #[error("Redis error: {0}")]
    RedisError(#[from] crate::infrastructure::error::redis::RedisError),

    #[error("Admin registration is not valid")]
    RegistrationNotValid,

    #[error("Password hashing error: {0}")]
    HashError(argon2::password_hash::Error),

    #[error("Mail error: {0}")]
    MailError(#[from] crate::domain::errors::mail_error::MailError),
}

impl From<argon2::password_hash::Error> for AdminError {
    fn from(err: argon2::password_hash::Error) -> Self {
        AdminError::HashError(err)
    }
}
