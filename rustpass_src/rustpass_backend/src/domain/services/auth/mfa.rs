use std::sync::Arc;

use redis::AsyncTypedCommands;
use uuid::Uuid;

use crate::{
    api::models::{
        auth::auth::{AuthResult, MfaVerifyRequest},
        redis::{mfa::RedisMfaSession, session::SessionValue},
    },
    app_state::AppState,
    domain::{
        errors::auth_error::AuthError,
        services::{
            auth::{
                jwt::create_jwt::create_jwt,
                refresh_token::{hash_refresh_token, new_refresh_token},
            },
            redis::redis_keys,
        },
    },
};

pub async fn login_with_mfa(
    verify_info: MfaVerifyRequest,
    state: Arc<AppState>,
) -> Result<AuthResult, AuthError> {
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    // Use the session token instead of user_id - no more exposing internal IDs
    let mfa_data: Option<String> = redis_conn
        .get(redis_keys::mfa_session_key(&verify_info.mfa_session_token))
        .await?;

    let mfa_data = mfa_data.ok_or(AuthError::WrongCredentials)?;
    let mfa_session: RedisMfaSession = serde_json::from_str(&mfa_data)?;

    let attempts_key = redis_keys::mfa_attempts_key(&verify_info.mfa_session_token);
    let current_attempts: i32 = redis_conn
        .get(&attempts_key)
        .await?
        .unwrap_or("0".to_string())
        .parse()
        .unwrap_or(0);

    if current_attempts >= 5 {
        return Err(AuthError::WrongCredentials);
    }

    if mfa_session.code != verify_info.code {
        let ttl_seconds: u64 = 300;
        let new_attempts = current_attempts + 1;
        let _: () = redis_conn
            .set_ex(&attempts_key, new_attempts, ttl_seconds)
            .await?;
        return Err(AuthError::WrongCredentials);
    }

    let _ = redis_conn
        .del(redis_keys::mfa_session_key(&verify_info.mfa_session_token))
        .await?;
    let _ = redis_conn.del(&attempts_key).await?;

    let sid = Uuid::new_v4();
    let refresh_token = new_refresh_token();
    let refresh_hash = hash_refresh_token(&refresh_token);

    let created_at = chrono::Utc::now().timestamp();

    let session = SessionValue {
        user_id: mfa_session.user_id,
        refresh_hash: refresh_hash.clone(),
        created_at,
    };

    let session_json = serde_json::to_string(&session)?;

    let _: () = redis_conn
        .set_ex(
            redis_keys::session_key(&sid),
            session_json,
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;
    let _ = redis_conn
        .sadd(
            redis_keys::user_sessions_key(&mfa_session.user_id),
            sid.to_string(),
        )
        .await?;
    let _ = redis_conn
        .expire(
            redis_keys::user_sessions_key(&mfa_session.user_id),
            state.cfg.refresh_token_expiry_seconds as i64,
        )
        .await?;
    let _: () = redis_conn
        .set_ex(
            redis_keys::refresh_token_key(&refresh_hash),
            sid.to_string(),
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;

    let jwt = create_jwt(
        &state.cfg.jwt_secret.clone().into_bytes(),
        mfa_session.user_id,
        &sid.to_string(),
        "rustpass_audience",
        mfa_session.role_id,
        "rustpass_issuer",
        state.cfg.jwt_expiry_seconds,
        mfa_session.realm_id,
    )?;

    Ok(AuthResult {
        token: jwt,
        refresh_token,
        ttl: state.cfg.jwt_expiry_seconds,
    })
}
