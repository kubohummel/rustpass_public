use crate::api::models::protocol::oidc_auth_response::OidcAuthResponse;
use crate::app_state::AppState;
use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::oidc::auth_query::OidcAuthQuery;
use crate::domain::models::oidc::prompt::Prompt;
use crate::domain::services::auth::oidc::validate_auth_request::validate_authorize_request;
use crate::infrastructure::redis::create_temp_session::create_temp_session;
use crate::infrastructure::redis::get_client_session::get_client_session;
use crate::infrastructure::redis::store_auth_data::store_auth_code;
use axum::Json;
use std::sync::Arc;
use tower_cookies::Cookies;
use uuid::Uuid;

pub async fn oidc_auth(
    state: Arc<AppState>,
    cookies: Cookies,
    realm_id: Uuid,
    query: OidcAuthQuery,
) -> Result<Json<OidcAuthResponse>, OidcError> {
    // validate the request
    let validated = validate_authorize_request(state.clone(), realm_id, query).await?;

    // check if user has session
    let sso_session_id = cookies
        .get("SSO_SESSION")
        .and_then(|c| Uuid::parse_str(c.value()).ok());

    // prompt=login forces ignoring SSO
    let force_login = matches!(validated.prompt, Prompt::Login);

    // resolve user session -> user_id from Redis
    let user_session = if !force_login && let Some(sid) = sso_session_id {
        match get_client_session(&state.redis_client, sid)
            .await
            .map_err(|e| OidcError::RedisError(e))?
        {
            Some(sess) => Some(sess),
            None => None,
        }
    } else {
        None
    };

    // If prompt is None and no user session, return error
    if matches!(validated.prompt, Prompt::None) && user_session.is_none() {
        let redirect_to = format!(
            "{}?error=login_required&state={}",
            validated.redirect_uri,
            validated.state.clone().unwrap_or_default()
        );
        return Ok(Json(OidcAuthResponse::ErrorRedirect {
            redirect_to,
            error: "login_required".to_string(),
            state: validated.state.clone(),
        }));
    }

    let code = Uuid::new_v4().to_string();

    // if user has a session -> generate auth code and redirect
    if let Some(session) = user_session {
        store_auth_code(
            &state.redis_client,
            &code,
            &validated,
            session.user_id,
            session.auth_time,
        )
        .await
        .map_err(|e| OidcError::RedisError(e))?;

        let mut redirect_to = format!("{}?code={}", validated.redirect_uri, code);
        if let Some(state_param) = &validated.state {
            redirect_to.push_str(&format!("&state={}", state_param));
        }

        return Ok(Json(OidcAuthResponse::Redirect { redirect_to }));
    }

    // no user session -> create temp auth session and redirect to login URL
    create_temp_session(&state.redis_client, validated, code.clone())
        .await
        .map_err(|e| OidcError::RedisError(e))?;
    Ok(Json(OidcAuthResponse::LoginRequired {
        login_url: format!("/oidc-login/{}/{}", realm_id, code),
    }))
}
