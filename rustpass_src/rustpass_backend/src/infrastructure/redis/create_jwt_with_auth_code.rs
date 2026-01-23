use redis::AsyncTypedCommands;
use uuid::Uuid;

use crate::infrastructure::{error::redis::RedisError, redis::constants::AUTH_CODE_JWT_PREFIX};

pub async fn create_jwt_with_auth_code(
    redis_client: &redis::Client,
    auth_code: Uuid,
    jwt: String,
) -> Result<(), RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("{AUTH_CODE_JWT_PREFIX}{auth_code}");

    conn.set_ex(&key, jwt, 60).await?;

    Ok(())
}
