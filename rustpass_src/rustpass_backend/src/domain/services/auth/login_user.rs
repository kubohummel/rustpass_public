use crate::api::models::auth::auth::{LoginRequest, MfaRequiredResponse};
use crate::api::models::redis::mfa::RedisMfaSession;
use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::verify_user::verify_user_password;
use crate::domain::services::mail::send_mfa_code_mail::send_mfa_code_mail;
use crate::domain::services::redis::redis_keys;
use crate::infrastructure::repositories::user::get_user_by_username;
use redis::AsyncCommands;
use std::sync::Arc;
use uuid::Uuid;

pub enum LoginResponse {
    MfaRequired(MfaRequiredResponse),
}

pub async fn login_user(
    login_info: LoginRequest,
    state: Arc<AppState>,
) -> Result<LoginResponse, AuthError> {
    let client = state.pool.get().await?;
    let user = get_user_by_username(&login_info.username, &client).await?;
    let user = user.ok_or(AuthError::WrongCredentials)?;
    verify_user_password(login_info.password.as_str(), &user)?;

    let code: u32 = {
        use rand::Rng;
        let mut rng = rand::rng();
        rng.random_range(100_000..1_000_000)
    };
    let code_str = code.to_string();

    let mut conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let mfa_session_token = Uuid::new_v4().to_string();

    let mfa_data = RedisMfaSession {
        user_id: user.id,
        code: code_str.clone(),
        email: user.email.clone(),
        realm_id: user.realm_id,
        role_id: user.role_id,
    };

    let mfa_json = serde_json::to_string(&mfa_data)?;
    let _: () = conn
        .set_ex(
            redis_keys::mfa_session_key(&mfa_session_token),
            mfa_json,
            300, // 5 minutes
        )
        .await?;

    send_mfa_code_mail(state, &user.email, &code_str)
        .await
        .map_err(|err| {
            eprintln!("Failed to send MFA code email to {}: {}", user.email, err);
            AuthError::WrongCredentials
        })?;

    let masked_email = mask_email(&user.email);

    Ok(LoginResponse::MfaRequired(MfaRequiredResponse {
        masked_email,
        mfa_session_token,
    }))
}

fn mask_email(email: &str) -> String {
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        // If the email format is unexpected, do not echo it back.
        // Return a generic, non-identifying masked placeholder instead.
        return "*****".to_string();
    }

    let local = parts[0];
    let domain = parts[1];

    if local.is_empty() || domain.is_empty() {
        // Also treat empty local or domain parts as invalid and avoid leaking the original.
        return "*****".to_string();
    }
    let masked_local = if local.len() <= 8 {
        if local.len() <= 1 {
            "*****".to_string()
        } else {
            format!("{}*****", &local[..1])
        }
    } else {
        format!("{}*****{}", &local[..5], &local[local.len() - 3..])
    };

    format!("{}@{}", masked_local, domain)
}
