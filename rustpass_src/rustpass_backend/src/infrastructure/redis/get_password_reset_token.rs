use redis::AsyncCommands;

use super::store_password_reset_token::PasswordResetData;

pub async fn get_password_reset_token(
    redis_client: &redis::Client,
    email: &str,
) -> Result<Option<PasswordResetData>, redis::RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("password_reset:{}", email);

    let json: Option<String> = conn.get(&key).await?;

    match json {
        Some(j) => {
            let data: PasswordResetData = serde_json::from_str(&j).map_err(|e| {
                redis::RedisError::from((
                    redis::ErrorKind::Serialize,
                    "deserialization error",
                    e.to_string(),
                ))
            })?;
            Ok(Some(data))
        }
        None => Ok(None),
    }
}
