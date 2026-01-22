use redis::{AsyncTypedCommands, RedisError};
use uuid::Uuid;

use crate::infrastructure::{
    models::redis::client_session::ClientSession, redis::constants::SESSION_PREFIX,
};

pub async fn create_redis_client_session(
    redis_client: &redis::Client,
    user_id: Uuid,
    session_id: Uuid,
    service: Uuid,
) -> Result<(), RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("{SESSION_PREFIX}{session_id}");

    let auth_time = chrono::Utc::now();

    let expires_at: u64 = 24 * 60 * 60; // 24 hours in seconds

    let client_session = ClientSession::new(
        session_id.to_string(),
        user_id.to_string(),
        expires_at,
        auth_time.timestamp(),
        vec![service],
    );

    let _ = conn
        .set_ex(
            &key,
            serde_json::to_string(&client_session).map_err(|e| {
                RedisError::from((
                    redis::ErrorKind::Serialize,
                    "Failed to serialize updated client session",
                    format!("{}", e),
                ))
            })?,
            expires_at,
        )
        .await?;

    Ok(())
}
