use redis::AsyncTypedCommands;

use crate::infrastructure::error::redis::RedisError;

pub async fn delete_temp_session(
    redis_client: &redis::Client,
    temp_session_id: &str,
) -> Result<bool, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let deleted = conn.del(temp_session_id).await?;

    match deleted {
        0 => Ok(false),
        _ => Ok(true),
    }
}
