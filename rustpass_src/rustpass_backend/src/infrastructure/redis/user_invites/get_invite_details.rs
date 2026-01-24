use redis::AsyncTypedCommands;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    api::models::redis::invite::RedisInvite,
    app_state::AppState,
    infrastructure::{error::redis::RedisError, redis::constants::USER_INVITE_DETAILS_PREFIX},
};

pub async fn get_invite_details(
    state: Arc<AppState>,
    token: Uuid,
) -> Result<RedisInvite, RedisError> {
    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    println!("{}{}", USER_INVITE_DETAILS_PREFIX, token);
    let invite_data: Option<String> = redis
        .get(format!("{}{}", USER_INVITE_DETAILS_PREFIX, token))
        .await?;

    println!("kokot");
    let invite_data = invite_data.ok_or(RedisError::InviteNotFound)?;
    println!("kokot");
    let redis_invite: RedisInvite = serde_json::from_str(&invite_data)?;
    Ok(redis_invite)
}
