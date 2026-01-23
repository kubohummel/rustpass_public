use redis::AsyncTypedCommands;
use uuid::Uuid;

use crate::{
    api::models::redis::invite::RedisInvite,
    app_state::AppState,
    infrastructure::{error::redis::RedisError, redis::constants::INVITE_DETAILS_PREFIX},
};

pub async fn get_invite_details(state: &AppState, token: Uuid) -> Result<RedisInvite, RedisError> {
    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let invite_data: Option<String> = redis
        .get(format!("{}{}", INVITE_DETAILS_PREFIX, token))
        .await?;

    let invite_data = invite_data.ok_or(RedisError::InviteNotFound)?;

    let redis_invite: RedisInvite = serde_json::from_str(&invite_data)?;
    Ok(redis_invite)
}
