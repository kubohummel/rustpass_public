use redis::AsyncTypedCommands;
use uuid::Uuid;

use crate::infrastructure::{
    models::redis::client_session::ClientSession, redis::constants::SESSION_PREFIX,
};

pub async fn create_redis_client_session(
    redis_pool: &redis::Client,
    user_id: Uuid,
    session_id: Uuid,
    service: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = redis_pool.get_multiplexed_async_connection().await?;

    let key = format!("{SESSION_PREFIX}{session_id}");

    let auth_time = chrono::Utc::now();

    let expires_at = auth_time
        .checked_add_signed(chrono::Duration::hours(24))
        .unwrap()
        .timestamp();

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
            serde_json::to_string(&client_session)?,
            expires_at as u64,
        )
        .await?;

    Ok(())
}
