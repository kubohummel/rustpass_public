use crate::api::models::redis::invite::RedisInvite;
use crate::api::models::user::invite_user_request::InviteUserRequest;
use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::services::mail::send_invite_mail;
use crate::domain::services::redis::redis_keys;
use crate::infrastructure::repositories;
use redis::AsyncTypedCommands;
use std::sync::Arc;
use uuid::Uuid;

pub async fn invite_user(state: Arc<AppState>, data: InviteUserRequest) -> Result<(), UserError> {
    let client = state.pool.get().await?;

    let existing_user = repositories::user::get_user_by_email(&data.email, &client).await?;
    if existing_user.is_some() {
        return Err(UserError::UserAlreadyExists);
    }

    let invite_code = Uuid::new_v4();

    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let redis_invite_dto = RedisInvite {
        email: data.email.clone(),
        realm_id: data.realm_id,
        token: invite_code.to_string(),
        role_id: data.role,
        invited_by: data.user_id,
        first_name: data.first_name,
        last_name: data.last_name,
        username: data.username,
    };

    let _: () = redis_conn
        .set_ex(
            redis_keys::invite_key(&invite_code),
            serde_json::to_string(&redis_invite_dto)?,
            60 * 60 * 24 * 7, // 7 days expiration
        )
        .await?;

    send_invite_mail::send_invite_mail(&state, &data.email, &invite_code).await?;
    Ok(())
}
