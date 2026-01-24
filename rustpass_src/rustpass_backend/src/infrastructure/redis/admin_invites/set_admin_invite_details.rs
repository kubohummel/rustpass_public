use crate::api::models::redis::admin_invite::RedisAdminInvite;
use crate::app_state::AppState;
use crate::infrastructure::error::redis::RedisError;
use crate::infrastructure::redis::constants;
use redis::AsyncTypedCommands;
use std::sync::Arc;

pub async fn set_admin_invite_details(
    state: Arc<AppState>,
    invite_details: &RedisAdminInvite,
) -> Result<(), RedisError> {
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let key = format!(
        "{}{}",
        constants::ADMIN_INVITE_DETAILS_PREFIX,
        invite_details.token
    );

    let _ = redis_conn
        .set_ex(
            key,
            serde_json::to_string(&invite_details)?,
            60 * 60 * 24 * 7, // 7 days expiration
        )
        .await?;

    Ok(())
}
