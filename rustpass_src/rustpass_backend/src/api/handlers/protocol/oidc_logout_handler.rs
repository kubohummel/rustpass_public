use axum::{
    Json,
    extract::{Query, State},
};
use axum_macros::debug_handler;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_cookies::Cookies;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    domain::{errors::oidc_error::OidcError, services::auth::oidc::oidc_logout::oidc_logout},
};

#[derive(Deserialize)]
pub struct OidcLogoutQuery {
    pub post_logout_redirect_uri: Option<String>,
}

#[derive(Serialize)]
pub struct OidcLogoutResponse {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_to: Option<String>,
}

#[debug_handler]
pub async fn oidc_logout_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<OidcLogoutQuery>,
    cookies: Cookies,
) -> Result<Json<OidcLogoutResponse>, OidcError> {
    // Try to get the session ID from the cookie
    let session_id = cookies
        .get("SSO_SESSION")
        .and_then(|c| Uuid::parse_str(c.value()).ok());

    let (redirect_uri, clear_cookie) =
        oidc_logout(state, session_id, query.post_logout_redirect_uri).await?;

    // Set the expired cookie to clear it
    cookies.add(clear_cookie);

    Ok(Json(OidcLogoutResponse {
        message: "Successfully logged out".to_string(),
        redirect_to: redirect_uri,
    }))
}
