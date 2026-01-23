use crate::infrastructure::{
    error::redis::RedisError, models::redis::temp_session::TempSession,
    redis::constants::TEMP_SESSION_PREFIX,
};
use redis::AsyncTypedCommands;

pub async fn create_temp_session(
    redis_client: &redis::Client, /*nejake dalsie veci */
) -> Result<(), RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let temp_session = TempSession::new(/* nejake parametre */);

    let json = serde_json::to_string(&temp_session)?;

    let key = format!("{TEMP_SESSION_PREFIX}{}", temp_session.id);

    let _: () = conn
        .set_ex(&key, json, temp_session.expires_at as u64)
        .await?;

    Ok(())
}
