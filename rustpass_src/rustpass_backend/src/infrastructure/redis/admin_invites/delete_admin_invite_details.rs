use redis::AsyncTypedCommands;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    infrastructure::{error::redis::RedisError, redis::constants::ADMIN_INVITE_DETAILS_PREFIX},
};

pub async fn delete_admin_invite_details(
    state: Arc<AppState>,
    token: Uuid,
) -> Result<bool, RedisError> {
    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let key = format!("{}{}", ADMIN_INVITE_DETAILS_PREFIX, token);
    let deleted = redis.del(&key).await?;

    Ok(deleted > 0)
}
