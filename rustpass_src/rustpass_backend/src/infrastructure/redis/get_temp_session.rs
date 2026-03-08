use redis::AsyncTypedCommands;

use crate::infrastructure::{
    error::redis::RedisError, models::redis::temp_session::TempSession,
    redis::constants::AUTH_CODE_TEMP_SESSION_PREFIX,
};

pub async fn get_temp_session(
    redis_client: &redis::Client,
    temp_session_id: &str,
) -> Result<Option<TempSession>, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    match conn
        .get(format!("{AUTH_CODE_TEMP_SESSION_PREFIX}{temp_session_id}"))
        .await?
    {
        None => Ok(None),
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
    }
}
