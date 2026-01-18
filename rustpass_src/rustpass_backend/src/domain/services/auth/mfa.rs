use std::sync::Arc;

use redis::AsyncTypedCommands;
use uuid::Uuid;

use crate::{
    api::models::{
        auth::auth::{AuthResult, MfaVerifyRequest},
        redis::{mfa::RedisMfaCode, session::SessionValue},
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
    infrastructure::repositories::permission::get_all_user_permissions,
};

pub async fn login_with_mfa(
    verify_info: MfaVerifyRequest,
    state: Arc<AppState>,
) -> Result<AuthResult, AuthError> {
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let mfa_data: Option<String> = redis_conn
        .get(redis_keys::mfa_code_key(verify_info.user_id))
        .await?;

    let mfa_data = mfa_data.ok_or(AuthError::WrongCredentials)?;
    let mfa_code: RedisMfaCode = serde_json::from_str(&mfa_data)?;

    // Rate limiting: track failed MFA attempts per user in Redis
    let attempts_key = format!("mfa_attempts:{}", verify_info.user_id);
    let current_attempts_opt: Option<i32> = redis_conn.get(&attempts_key).await?;
    let current_attempts = current_attempts_opt.unwrap_or(0);
    let max_attempts: i32 = 5;

    if current_attempts >= max_attempts {
        // Do not leak that the user is locked out; keep the generic error
        return Err(AuthError::WrongCredentials);
    }

    if mfa_code.code != verify_info.code {
        let ttl_seconds: usize = 300; // lockout window for counting attempts
        let new_attempts = current_attempts + 1;
        let _: () = redis_conn
            .set_ex(&attempts_key, new_attempts, ttl_seconds)
            .await?;
        return Err(AuthError::WrongCredentials);
    }

    // Successful verification: clear both the MFA code and the attempts counter
    let _ = redis_conn
        .del(redis_keys::mfa_code_key(verify_info.user_id))
        .await?;
    let _ = redis_conn.del(&attempts_key).await?;

    let client = state.pool.get().await?;

    let permissions = get_all_user_permissions(client, verify_info.user_id)
        .await?
        .iter()
        .map(|p| p.name.clone())
        .collect::<Vec<String>>();

    let sid = Uuid::new_v4();
    let refresh_token = new_refresh_token();
    let refresh_hash = hash_refresh_token(&refresh_token);

    let created_at = chrono::Utc::now().timestamp();

    let session = SessionValue {
        user_id: verify_info.user_id.to_string(),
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
    let _: () = redis_conn
        .set_ex(
            redis_keys::refresh_token_key(&refresh_hash),
            sid.to_string(),
            state.cfg.refresh_token_expiry_seconds,
        )
        .await?;

    let jwt = create_jwt(
        &state.cfg.jwt_secret.clone().into_bytes(),
        &verify_info.user_id.to_string(),
        &sid.to_string(),
        "rustpass_audience",
        permissions,
        "rustpass_issuer",
        state.cfg.jwt_expiry_seconds,
    )?;

    Ok(AuthResult {
        token: jwt,
        refresh_token,
        ttl: state.cfg.jwt_expiry_seconds,
    })
}
