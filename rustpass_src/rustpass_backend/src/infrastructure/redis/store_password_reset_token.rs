use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PasswordResetData {
    pub token: String,
    pub return_to: Option<String>,
}

pub async fn store_password_reset_token(
    redis_client: &redis::Client,
    email: &str,
    token: &str,
    return_to: Option<String>,
    ttl_seconds: u64,
) -> Result<(), redis::RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("password_reset:{}", email);

    let data = PasswordResetData {
        token: token.to_string(),
        return_to,
    };

    let json = serde_json::to_string(&data).map_err(|e| {
        redis::RedisError::from((
            redis::ErrorKind::Serialize,
            "serialization error",
            e.to_string(),
        ))
    })?;

    let _: () = conn.set_ex(key, json, ttl_seconds).await?;

    Ok(())
}
