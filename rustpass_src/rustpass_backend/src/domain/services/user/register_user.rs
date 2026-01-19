use crate::api::models::redis::invite::RedisInvite;
use crate::api::models::user::register_user_request::RegisterUserRequest;
use crate::api::models::user::register_user_response::RegisterUserResponse;
use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::services::auth::hash_password::hash_password;
use crate::domain::services::redis::redis_keys;
use crate::infrastructure::dtos::user::create_user_dto::CreateUserDto;
use crate::infrastructure::repositories;
use redis::AsyncTypedCommands;
use std::sync::Arc;

pub async fn register_user(
    state: Arc<AppState>,
    user_data: RegisterUserRequest,
) -> Result<RegisterUserResponse, UserError> {
    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let redis_registration = redis
        .get(redis_keys::invite_key(&user_data.token))
        .await?
        .ok_or(UserError::RegistrationNotValid)?;

    let registration: RedisInvite = serde_json::from_str(&redis_registration)?;

    let user_repo_model = CreateUserDto {
        realm_id: registration.realm_id,
        email: registration.email,
        role_id: registration.role_id,
        created_by: Some(registration.invited_by),
        username: registration.username,
        password_hash: hash_password(&user_data.password)?,
        first_name: registration.first_name,
        last_name: registration.last_name,
    };

    let client = state.pool.get().await?;

    let user = repositories::user::create_user(user_repo_model, &client).await?;

    let realm = repositories::realm::get_realm(user.realm_id, &client)
        .await?
        .ok_or(UserError::RealmNotFound)?;

    let response = RegisterUserResponse {
        username: user.username,
        realm_name: realm.name,
    };

    Ok(response)
}
