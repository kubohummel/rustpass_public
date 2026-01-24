use std::sync::Arc;

use cookie::Cookie;
use redis::AsyncCommands;
use uuid::Uuid;

use crate::{
    api::models::{auth::oidc_login_payload::OidcLoginPayload, redis::mfa::RedisMfaSession},
    app_state::AppState,
    domain::{
        enums::roles::UserRole,
        errors::oidc_error::OidcError,
        services::{
            auth::{login_user::mask_email, verify_user::verify_admin_password},
            mail::send_mfa_code_mail::send_mfa_code_mail,
            redis::redis_keys,
        },
    },
    infrastructure::{
        redis::get_temp_session::get_temp_session,
        repositories::user,
    },
};

pub enum OidcLoginResult {
    MfaRequired {
        mfa_session_token: String,
        masked_email: String,
    },
    Success {
        redirect_uri: String,
        cookie: Cookie<'static>,
    },
}

pub async fn oidc_login(
    state: Arc<AppState>,
    auth_code: String,
    oidc_login_payload: OidcLoginPayload,
) -> Result<OidcLoginResult, OidcError> {
    let temp_session = get_temp_session(&state.redis_client, &auth_code).await?;

    let temp_session = match temp_session {
        Some(sess) => sess,
        None => return Err(OidcError::SessionNotFound),
    };

    // Verify the session has validated auth before proceeding
    if temp_session.validated_auth.is_none() {
        return Err(OidcError::SessionNotFound);
    }

    let mut conn = state.pool.get().await?;

    let user = user::get_user_by_email_internal(&oidc_login_payload.email, &mut conn).await?;

    let user = match user {
        Some(user) => user,
        None => return Err(OidcError::UnauthorizedClient),
    };

    verify_admin_password(&oidc_login_payload.password, &user.password_hash)
        .map_err(|_| OidcError::UnauthorizedClient)?;

    // Generate MFA code
    let code: u32 = {
        use rand::Rng;
        let mut rng = rand::rng();
        rng.random_range(100_000..1_000_000)
    };
    let code_str = code.to_string();

    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let mfa_session_token = Uuid::new_v4().to_string();

    // Store MFA session with auth_code reference for OIDC flow
    let mfa_data = RedisMfaSession {
        user_id: user.id,
        code: code_str.clone(),
        email: user.email.clone(),
        realm_id: user.realm_id,
        role_id: UserRole::Admin, // Users accessing via OIDC get Admin role by default
    };

    let mfa_json = serde_json::to_string(&mfa_data)?;
    let _: () = redis_conn
        .set_ex(
            redis_keys::mfa_session_key(&mfa_session_token),
            mfa_json,
            300, // 5 minutes
        )
        .await?;

    // Store auth_code reference in MFA session for later lookup
    let _: () = redis_conn
        .set_ex(
            format!("oidc:mfa:{}:auth_code", mfa_session_token),
            &auth_code,
            300, // 5 minutes
        )
        .await?;

    // Send MFA email
    send_mfa_code_mail(state, &user.email, &code_str)
        .await
        .map_err(|_| OidcError::InternalServerError)?;

    let masked_email = mask_email(&user.email);

    Ok(OidcLoginResult::MfaRequired {
        mfa_session_token,
        masked_email,
    })
}
