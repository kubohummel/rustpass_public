use crate::domain::models::oidc::validated_auth::ValidatedOidcAuth;
use crate::infrastructure::redis::constants::AUTH_CODE_TEMP_SESSION_PREFIX;
use crate::infrastructure::{error::redis::RedisError, models::redis::temp_session::TempSession};
use redis::AsyncTypedCommands;

pub async fn create_temp_session(
    redis_client: &redis::Client,
    validated_auth: ValidatedOidcAuth,
    key: String,
) -> Result<TempSession, RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let temp_session = TempSession::new(Some(validated_auth));

    let json = serde_json::to_string(&temp_session)?;

    let _: () = conn
        .set_ex(
            format!("{AUTH_CODE_TEMP_SESSION_PREFIX}{key}"),
            json,
            temp_session.expires_at as u64,
        )
        .await?;

    Ok(temp_session)
}
