use crate::api::models::admin::invite_admin_request::InviteAdminRequest;
use crate::api::models::redis::admin_invite::RedisAdminInvite;
use crate::app_state::AppState;
use crate::domain::enums::roles::UserRole;
use crate::domain::errors::admin_error::AdminError;
use crate::domain::services::mail::send_admin_invite_mail::send_admin_invite_mail;
use crate::infrastructure::redis::admin_invites::set_admin_invite_details::set_admin_invite_details;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn invite_admin(
    state: Arc<AppState>,
    data: InviteAdminRequest,
) -> Result<(), AdminError> {
    let client = state.pool.get().await?;

    // Check if admin with this email already exists
    let existing_admin =
        repositories::admin::get_admin_by_email_with_password(&data.email, &client).await?;
    if existing_admin.is_some() {
        return Err(AdminError::AdminAlreadyExists);
    }

    let invite_token = Uuid::new_v4();

    let redis_invite = RedisAdminInvite {
        email: data.email.clone(),
        realm_id: match data.role {
            UserRole::SystemAdmin => None,
            _ => Some(data.realm_id.ok_or(AdminError::RealmNotFound)?),
        },
        role: data.role,
        token: invite_token,
        invited_by: data.invited_by,
        first_name: data.first_name,
        last_name: data.last_name,
    };

    set_admin_invite_details(state.clone(), &redis_invite).await?;

    send_admin_invite_mail(state, &data.email, &invite_token).await?;

    Ok(())
}
