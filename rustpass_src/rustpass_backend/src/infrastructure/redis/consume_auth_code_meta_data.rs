use crate::domain::models::oidc::auth_code_meta_data::AuthCodeMetaData;
use crate::infrastructure::{
    error::redis::RedisError, redis::constants::AUTH_CODE_META_DATA_PREFIX,
};
use redis::AsyncCommands;

pub async fn consume_auth_code_meta_data(
    redis_client: &redis::Client,
    auth_code: &str,
) -> Result<Option<AuthCodeMetaData>, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("{AUTH_CODE_META_DATA_PREFIX}{}", auth_code);
    let value: Option<String> = AsyncCommands::get_del(&mut conn, &key).await?;

    let Some(raw) = value else {
        return Ok(None);
    };

    let payload: AuthCodeMetaData = serde_json::from_str(&raw)?;
    Ok(Some(payload))
}
