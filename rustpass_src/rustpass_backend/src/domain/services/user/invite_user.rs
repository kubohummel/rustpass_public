use crate::api::models::redis::invite::RedisInvite;
use crate::api::models::user::invite_user_request::InviteUserRequest;
use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::services::mail::send_invite_mail;
use crate::infrastructure::redis::user_invites::set_invite_details::set_invite_details;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn invite_user(state: Arc<AppState>, data: InviteUserRequest) -> Result<(), UserError> {
    let client = state.pool.get().await?;

    println!("kokot");
    let existing_user = repositories::user::get_user_by_email(&data.email, &client).await?;
    if existing_user.is_some() {
        return Err(UserError::UserAlreadyExists);
    }
    println!("kokot");

    let invite_code = Uuid::new_v4();

    let redis_invite_dto = RedisInvite {
        email: data.email.clone(),
        realm_id: data.realm_id,
        token: invite_code,
        invited_by: data.user_id,
        first_name: data.first_name,
        last_name: data.last_name,
    };

    set_invite_details(state.clone(), &redis_invite_dto).await?;

    send_invite_mail::send_invite_mail(state, &data.email, &invite_code).await?;
    Ok(())
}
