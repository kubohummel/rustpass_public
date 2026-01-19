use crate::api::models::auth::auth::{AuthResult, RefreshRequest};
use crate::api::models::redis::session::SessionValue;
use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::jwt::create_jwt::create_jwt;
use crate::domain::services::auth::refresh_token::{hash_refresh_token, new_refresh_token};
use crate::domain::services::redis::redis_keys;
use crate::infrastructure::repositories::user::get_user;
use redis::AsyncTypedCommands;
use std::str::FromStr;
use std::sync::Arc;
use uuid::Uuid;

pub async fn refresh_user(
    state: Arc<AppState>,
    refresh_request: RefreshRequest,
) -> Result<AuthResult, AuthError> {
    //todo check if the result will be LoginResult
    let raw = refresh_request.refresh_token;
    let refresh_hash = hash_refresh_token(&raw);

    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let session_key = redis_conn
        .get(redis_keys::refresh_token_key(&refresh_hash))
        .await?
        .ok_or(AuthError::WrongCredentials)?;

    let session_json = redis_conn
        .get(redis_keys::session_key(
            &Uuid::from_str(&session_key).map_err(|_| AuthError::WrongCredentials)?,
        ))
        .await?
        .ok_or(AuthError::WrongCredentials)?;

    let mut session: SessionValue =
        serde_json::from_str(&session_json).map_err(AuthError::SerdeError)?;

    // rotate refresh token
    let new_raw = new_refresh_token();
    let new_refresh_hash = hash_refresh_token(&new_raw);

    session.refresh_hash = new_refresh_hash.clone();

    let session_json_new = serde_json::to_string(&session)?;

    let session_uuid = Uuid::from_str(&session_key).map_err(|_| AuthError::WrongCredentials)?;

    let _: () = redis_conn
        .set_ex(
            redis_keys::session_key(&session_uuid),
            session_json_new,
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;
    let _: () = redis_conn
        .set_ex(
            redis_keys::refresh_token_key(&new_refresh_hash),
            &session_key, //todo why am i not sending &session_key here
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;
    redis_conn
        .del(redis_keys::refresh_token_key(&refresh_hash))
        .await?;

    // new jwt
    let client = state.pool.get().await?;
    let user_id_i64: i64 = session.user_id.parse().unwrap_or_default();
    let user = get_user(user_id_i64, &client).await?;
    let user = user.ok_or(AuthError::WrongCredentials)?;

    // let permissions = get_all_user_permissions(client, user_id_i64)
    //     .await?
    //     .iter()
    //     .map(|p| p.name.clone())
    //     .collect::<Vec<String>>();

    let jwt = create_jwt(
        &state.cfg.jwt_secret.clone().into_bytes(),
        &session.user_id,
        &session_key.replace("sid:", ""),
        "rustpass_audience",
        user.role_id,
        "rustpass_issuer",
        state.cfg.jwt_expiry_seconds,
        user.realm_id,
    )?;

    Ok(AuthResult {
        token: jwt,
        refresh_token: new_raw,
        ttl: state.cfg.jwt_expiry_seconds,
    })
}
