use std::sync::Arc;

use cookie::Cookie;
use redis::AsyncTypedCommands;
use uuid::Uuid;

use crate::{
    api::models::redis::mfa::RedisMfaSession,
    app_state::AppState,
    domain::{
        errors::oidc_error::OidcError,
        services::{auth::cookie::create_session_cookie, redis::redis_keys},
    },
    infrastructure::redis::{
        create_client_session::create_redis_client_session,
        create_validated_session::create_validated_session,
        delete_temp_session::delete_temp_session, get_temp_session::get_temp_session,
    },
};

pub async fn oidc_mfa_verify(
    state: Arc<AppState>,
    mfa_session_token: String,
    code: String,
) -> Result<(String, Cookie<'static>), OidcError> {
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let mfa_data: Option<String> = redis_conn
        .get(redis_keys::mfa_session_key(&mfa_session_token))
        .await?;

    let mfa_data = mfa_data.ok_or(OidcError::InvalidCode)?;
    let mfa_session: RedisMfaSession = serde_json::from_str(&mfa_data)?;

    let attempts_key = redis_keys::mfa_attempts_key(&mfa_session_token);
    let current_attempts: i32 = redis_conn
        .get(&attempts_key)
        .await?
        .unwrap_or("0".to_string())
        .parse()
        .unwrap_or(0);

    if current_attempts >= 5 {
        return Err(OidcError::InvalidCode);
    }

    if mfa_session.code != code {
        let ttl_seconds: u64 = 300;
        let new_attempts = current_attempts + 1;
        let _: () = redis_conn
            .set_ex(&attempts_key, new_attempts, ttl_seconds)
            .await?;
        return Err(OidcError::InvalidCode);
    }

    let auth_code: Option<String> = redis_conn
        .get(format!("oidc:mfa:{}:auth_code", mfa_session_token))
        .await?;

    let auth_code = auth_code.ok_or(OidcError::SessionNotFound)?;

    let temp_session = get_temp_session(&state.redis_client, &auth_code).await?;

    let temp_session = match temp_session {
        Some(sess) => sess,
        None => return Err(OidcError::SessionNotFound),
    };

    let validated_session = match temp_session.validated_auth {
        Some(sess) => sess,
        None => return Err(OidcError::SessionNotFound),
    };

    let redirect_uri = validated_session.redirect_uri.clone();

    let _ = redis_conn
        .del(redis_keys::mfa_session_key(&mfa_session_token))
        .await?;
    let _ = redis_conn.del(&attempts_key).await?;
    let _ = redis_conn
        .del(format!("oidc:mfa:{}:auth_code", mfa_session_token))
        .await?;

    delete_temp_session(&state.redis_client, &auth_code).await?;

    create_validated_session(&state.redis_client, validated_session, &auth_code).await?;
    let session_id = Uuid::new_v4();

    create_redis_client_session(
        &state.redis_client,
        mfa_session.user_id,
        session_id,
        "oidc".to_string(),
    )
    .await?;

    let cookie = create_session_cookie(session_id);

    Ok((redirect_uri, cookie))
}
