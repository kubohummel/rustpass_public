use redis::AsyncTypedCommands;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    api::models::redis::admin_invite::RedisAdminInvite,
    app_state::AppState,
    infrastructure::{error::redis::RedisError, redis::constants::ADMIN_INVITE_DETAILS_PREFIX},
};

pub async fn get_admin_invite_details(
    state: Arc<AppState>,
    token: Uuid,
) -> Result<RedisAdminInvite, RedisError> {
    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let invite_data: Option<String> = redis
        .get(format!("{}{}", ADMIN_INVITE_DETAILS_PREFIX, token))
        .await?;

    let invite_data = invite_data.ok_or(RedisError::InviteNotFound)?;
    let redis_invite: RedisAdminInvite = serde_json::from_str(&invite_data)?;
    Ok(redis_invite)
}
