use redis::AsyncTypedCommands;

use crate::{
    domain::models::oidc::validated_auth::ValidatedOidcAuth,
    infrastructure::{error::redis::RedisError, redis::constants::AUTH_CODE_META_DATA_PREFIX},
};

pub async fn create_validated_session(
    redis_client: &redis::Client,
    temp_session: ValidatedOidcAuth,
    key: &str,
) -> Result<(), RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let json = serde_json::to_string(&temp_session)?;

    conn.set_ex(format!("{AUTH_CODE_META_DATA_PREFIX}{key}" ), json, 90)
        .await?;

    Ok(())
}
