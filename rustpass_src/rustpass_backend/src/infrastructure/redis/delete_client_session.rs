use crate::infrastructure::{error::redis::RedisError, redis::constants::SESSION_PREFIX};
use redis::AsyncTypedCommands;
use uuid::Uuid;

pub async fn delete_client_session(
    redis_client: &redis::Client,
    session_id: Uuid,
) -> Result<bool, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("{SESSION_PREFIX}{session_id}");

    let deleted = conn.del(&key).await?;

    match deleted {
        0 => Ok(false),
        _ => Ok(true),
    }
}
