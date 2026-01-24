use redis::AsyncTypedCommands;

use crate::{
    domain::models::oidc::validated_auth::ValidatedOidcAuth,
    infrastructure::error::redis::RedisError,
};

pub async fn create_validated_session(
    redis_client: &redis::Client,
    temp_session: ValidatedOidcAuth,
    key: &str,
) -> Result<(), RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let json = serde_json::to_string(&temp_session)?;

    conn.set_ex(key, json, 90).await?;

    Ok(())
}
