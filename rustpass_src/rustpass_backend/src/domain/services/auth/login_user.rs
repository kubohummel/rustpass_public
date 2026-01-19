use crate::api::models::auth::auth::{AuthResult, LoginRequest};
use crate::api::models::redis::session::SessionValue;
use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::jwt::create_jwt::create_jwt;
use crate::domain::services::auth::refresh_token::{hash_refresh_token, new_refresh_token};
use crate::domain::services::auth::verify_user::verify_user_password;
use crate::domain::services::redis::redis_keys;
use crate::infrastructure::repositories::permission::get_all_user_permissions;
use crate::infrastructure::repositories::user::get_user_by_username;
use redis::AsyncCommands;
use std::sync::Arc;
use uuid::Uuid;

pub async fn login_user(
    login_info: LoginRequest,
    state: Arc<AppState>,
) -> Result<AuthResult, AuthError> {
    let client = state.pool.get().await?;
    let user = get_user_by_username(&login_info.username, &client).await?;
    let user = user.ok_or(AuthError::WrongCredentials)?;
    verify_user_password(login_info.password.as_str(), &user)?;

    let permissions = get_all_user_permissions(client, user.id)
        .await?
        .iter()
        .map(|p| p.name.clone())
        .collect::<Vec<String>>();

    let sid = Uuid::new_v4();
    let refresh_token = new_refresh_token();
    let refresh_hash = hash_refresh_token(&refresh_token);

    let created_at = chrono::Utc::now().timestamp();

    let mut conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let session = SessionValue {
        user_id: user.id.to_string(),
        refresh_hash: refresh_hash.clone(),
        created_at,
    };

    let session_json = serde_json::to_string(&session)?;

    let _: () = conn
        .set_ex(
            redis_keys::session_key(&sid),
            session_json,
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;
    let _: () = conn
        .set_ex(
            redis_keys::refresh_token_key(&refresh_hash),
            sid.to_string(),
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;

    let jwt = create_jwt(
        &state.cfg.jwt_secret.clone().into_bytes(),
        &user.id.to_string(),
        &sid.to_string(),
        "rustpass_audience",
        user.role_id,
        "rustpass_issuer",
        state.cfg.jwt_expiry_seconds,
        user.realm_id,
    )?;

    Ok(AuthResult {
        token: jwt,
        refresh_token,
        ttl: state.cfg.jwt_expiry_seconds,
    })
}
