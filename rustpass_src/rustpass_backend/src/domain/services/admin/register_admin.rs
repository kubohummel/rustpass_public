use crate::api::models::admin::register_admin_request::RegisterAdminRequest;
use crate::api::models::admin::register_admin_response::RegisterAdminResponse;
use crate::app_state::AppState;
use crate::domain::errors::admin_error::AdminError;
use crate::domain::models::admin::CreateAdmin;
use crate::domain::services::auth::hash_password::hash_password;
use crate::infrastructure::redis::admin_invites::delete_admin_invite_details::delete_admin_invite_details;
use crate::infrastructure::redis::admin_invites::get_admin_invite_details::get_admin_invite_details;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn register_admin(
    state: Arc<AppState>,
    admin_data: RegisterAdminRequest,
) -> Result<RegisterAdminResponse, AdminError> {
    // Get the invite details from Redis using infrastructure function
    let invite = get_admin_invite_details(state.clone(), admin_data.token).await?;

    // Create the admin model
    let admin = CreateAdmin {
        realm_id: invite.realm_id,
        email: invite.email.clone(),
        first_name: invite.first_name,
        last_name: invite.last_name,
        role: invite.role,
        password_hash: hash_password(&admin_data.password)?,
    };

    // Get a database connection
    let client = state.pool.get().await?;

    // Create the admin in the database
    let created_admin = repositories::admin::create_admin(&admin, &client).await?;

    // Delete the invite from Redis after successful registration
    let _ = delete_admin_invite_details(state.clone(), admin_data.token).await?;

    // Get realm name if the admin has a realm
    let realm_name = if let Some(realm_id) = created_admin.realm_id {
        let realm = repositories::realm::get_realm(realm_id, &client)
            .await?
            .ok_or(AdminError::RealmNotFound)?;
        Some(realm.name)
    } else {
        None
    };

    let response = RegisterAdminResponse {
        email: created_admin.email,
        role: created_admin.role,
        realm_name,
    };

    Ok(response)
}
