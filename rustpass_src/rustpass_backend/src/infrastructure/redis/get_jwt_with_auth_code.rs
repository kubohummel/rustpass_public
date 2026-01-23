use crate::infrastructure::{error::redis::RedisError, redis::constants::AUTH_CODE_JWT_PREFIX};
use redis::AsyncTypedCommands;

pub async fn get_jwt_with_auth_code(
    redis_client: &redis::Client,
    auth_code: &str,
) -> Result<Option<String>, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("{AUTH_CODE_JWT_PREFIX}{}", auth_code);
    let jwt: Option<String> = conn.get(&key).await?;

    Ok(jwt)
}
