use std::sync::Arc;

use cookie::Cookie;
use uuid::Uuid;

use crate::{
    api::models::auth::oidc_login_payload::OidcLoginPayload,
    app_state::AppState,
    domain::{
        errors::oidc_error::OidcError,
        services::auth::{cookie::create_session_cookie, verify_user::verify_admin_password},
    },
    infrastructure::{
        redis::{
            create_client_session::create_redis_client_session,
            create_validated_session::create_validated_session,
            delete_temp_session::delete_temp_session, get_temp_session::get_temp_session,
        },
        repositories::user::get_user_by_email,
    },
};

pub async fn oidc_login(
    state: Arc<AppState>,
    auth_code: String,
    oidc_login_payload: OidcLoginPayload,
) -> Result<(String, Cookie<'static>), OidcError> {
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

    let mut conn = state.pool.get().await?;

    let user = get_user_by_email(&oidc_login_payload.email, &mut conn).await?;

    let user = match user {
        Some(user) => user,
        None => {
            dbg!("kpkot");
            return Err(OidcError::UnauthorizedClient);
        }
    };

    verify_admin_password(&oidc_login_payload.password, &user.password_hash)
        .map_err(|_| OidcError::UnauthorizedClient)?;

    delete_temp_session(&state.redis_client, &auth_code).await?;

    create_validated_session(&state.redis_client, validated_session, &auth_code).await?;
    let session_id = Uuid::new_v4();

    create_redis_client_session(&state.redis_client, user.id, session_id, "oidc".to_string())
        .await?;

    let cookie = create_session_cookie(session_id);

    Ok((redirect_uri, cookie))
}
