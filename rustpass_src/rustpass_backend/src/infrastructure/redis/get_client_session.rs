use crate::infrastructure::error::redis::RedisError;
use crate::infrastructure::models::redis::client_session::ClientSession;
use crate::infrastructure::redis::constants::SESSION_PREFIX;
use uuid::Uuid;

pub async fn get_client_session(
    redis_client: &redis::Client,
    session_id: Uuid,
) -> Result<Option<ClientSession>, RedisError> {
    use redis::AsyncCommands;
    let mut conn = redis_client.get_multiplexed_async_connection().await?;
    let key = format!("{}{}", SESSION_PREFIX, session_id.to_string());
    let session_data: Option<String> = conn.get(&key).await?;
    match session_data {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}
