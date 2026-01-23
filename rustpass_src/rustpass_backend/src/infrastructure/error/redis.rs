use thiserror::Error;

#[derive(Debug, Error)]
pub enum RedisError {
    #[error("session not found: {0}")]
    RedisFailed(#[from] redis::RedisError),

    #[error("Deserialization error: {0}")]
    DeserializationError(#[from] serde_json::Error),

    #[error("Redis session not found: {0}")]
    SessionNotFound(String),

    #[error("Invite not found")]
    InviteNotFound,
}
