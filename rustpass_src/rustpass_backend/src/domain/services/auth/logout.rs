use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::refresh_token::hash_refresh_token;
use crate::domain::services::redis::redis_keys;
use redis::AsyncCommands;
use std::sync::Arc;
use uuid::Uuid;

pub async fn logout_admin(
    state: Arc<AppState>,
    user_id: Uuid,
    refresh_token: &str,
) -> Result<(), AuthError> {
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let refresh_hash = hash_refresh_token(refresh_token);
    let refresh_key = redis_keys::refresh_token_key(&refresh_hash);
    let _: () = redis_conn.del(refresh_key).await?;

    let sessions_key = redis_keys::user_sessions_key(&user_id);
    let session_ids: Vec<String> = redis_conn.smembers(&sessions_key).await?;

    for sid in session_ids {
        let sid_uuid = Uuid::parse_str(&sid).map_err(AuthError::InvalidSessionId)?;
        let _: () = redis_conn.del(redis_keys::session_key(&sid_uuid)).await?;
    }

    let _: () = redis_conn.del(&sessions_key).await?;

    Ok(())
}
