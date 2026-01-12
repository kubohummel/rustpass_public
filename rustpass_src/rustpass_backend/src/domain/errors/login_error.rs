use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoginError {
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
}
