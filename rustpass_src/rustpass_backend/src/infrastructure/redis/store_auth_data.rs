use crate::domain::models::sso::validated_auth::ValidatedOidcAuth;
use crate::infrastructure::error::redis::RedisError;
use crate::infrastructure::redis::constants::{AUTH_CODE_JWT_PREFIX, AUTH_CODE_PREFIX};
use redis::AsyncTypedCommands;
use uuid::Uuid;

pub async fn store_auth_code(
    redis: &redis::Client,
    code: &str,
    validated: &ValidatedOidcAuth,
    user_id: Uuid,
) -> Result<(), RedisError> {
    let mut conn = redis.get_multiplexed_async_connection().await?;
    let key = format!("{AUTH_CODE_JWT_PREFIX}{}", code);

    let payload = serde_json::json!({
        "user_id": user_id.to_string(),
        "client_id": validated.client.id.to_string(),
        "redirect_uri": validated.redirect_uri,
        "state": validated.state,
        "nonce": validated.nonce,
        "pkce": validated.pkce,
    });

    let _: () = conn.set_ex(&key, payload.to_string(), 90).await?;

    Ok(())
}
