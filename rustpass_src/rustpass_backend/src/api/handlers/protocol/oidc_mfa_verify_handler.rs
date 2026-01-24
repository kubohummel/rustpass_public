use axum::{
    Json,
    extract::{Query, State},
};
use axum_macros::debug_handler;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_cookies::Cookies;

use crate::{
    app_state::AppState,
    domain::{
        errors::oidc_error::OidcError, services::auth::oidc::oidc_mfa_verify::oidc_mfa_verify,
    },
};

#[derive(Deserialize)]
pub struct OidcMfaVerifyQuery {
    pub mfa_session_token: String,
}

#[derive(Deserialize)]
pub struct OidcMfaVerifyPayload {
    pub code: String,
}

#[derive(Serialize)]
pub struct OidcMfaVerifyResponse {
    pub redirect_to: String,
}

#[debug_handler]
pub async fn oidc_mfa_verify_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<OidcMfaVerifyQuery>,
    cookies: Cookies,
    Json(payload): Json<OidcMfaVerifyPayload>,
) -> Result<Json<OidcMfaVerifyResponse>, OidcError> {
    let (redirect_url, cookie) =
        oidc_mfa_verify(state, query.mfa_session_token, payload.code).await?;

    cookies.add(cookie);

    Ok(Json(OidcMfaVerifyResponse {
        redirect_to: redirect_url,
    }))
}
