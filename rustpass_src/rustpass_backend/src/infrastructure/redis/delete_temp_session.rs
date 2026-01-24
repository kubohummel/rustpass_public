use redis::AsyncTypedCommands;

use crate::infrastructure::error::redis::RedisError;
use crate::infrastructure::redis::constants::AUTH_CODE_TEMP_SESSION_PREFIX;

pub async fn delete_temp_session(
    redis_client: &redis::Client,
    temp_session_id: &str,
) -> Result<bool, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let deleted = conn
        .del(format!("{AUTH_CODE_TEMP_SESSION_PREFIX}{temp_session_id}"))
        .await?;

    match deleted {
        0 => Ok(false),
        _ => Ok(true),
    }
}
