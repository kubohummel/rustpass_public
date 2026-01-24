use crate::domain::models::oidc::validated_auth::ValidatedOidcAuth;
use crate::infrastructure::error::redis::RedisError;
use crate::infrastructure::redis::constants::AUTH_CODE_META_DATA_PREFIX;
use redis::AsyncTypedCommands;
use serde_json::json;
use uuid::Uuid;
use crate::domain::models::oidc::auth_code_meta_data::AuthCodeMetaData;

pub async fn store_auth_code(
    redis: &redis::Client,
    code: &str,
    validated: &ValidatedOidcAuth,
    user_id: Uuid,
    auth_time: i64,
) -> Result<(), RedisError> {
    let mut conn = redis.get_multiplexed_async_connection().await?;
    let key = format!("{AUTH_CODE_META_DATA_PREFIX}{}", code);

    let payload = AuthCodeMetaData{
        user_id,
        client_id: validated.client.id,
        redirect_uri: validated.redirect_uri.clone(),
        state: validated.state.clone(),
        nonce: validated.nonce.clone(),
        pkce: validated.pkce.clone(),
        scopes: validated.scopes.clone(),
        auth_time,
    };


    let _: () = conn.set_ex(&key, json!(payload).to_string(), 90).await?;

    Ok(())
}
