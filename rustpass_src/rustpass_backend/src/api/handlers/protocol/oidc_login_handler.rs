use axum::{
    Json,
    extract::{Query, State},
    response::IntoResponse,
};
use axum_macros::debug_handler;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_cookies::Cookies;

use crate::{
    api::models::auth::oidc_login_payload::OidcLoginPayload,
    app_state::AppState,
    domain::{errors::oidc_error::OidcError, services::auth::oidc::oidc_login::oidc_login},
};

#[derive(Deserialize)]
pub struct OidcLoginQuery {
    pub code: String,
}

#[derive(Serialize)]
pub struct OidcLoginResponse {
    pub redirect_to: String,
}

#[debug_handler]
pub async fn oidc_login_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<OidcLoginQuery>,
    cookies: Cookies,
    Json(payload): Json<OidcLoginPayload>,
) -> Result<Json<OidcLoginResponse>, OidcError> {
    let (redirect_url, cookie) = oidc_login(state, query.code, payload).await?;

    cookies.add(cookie);

    Ok(Json(OidcLoginResponse {
        redirect_to: redirect_url,
    }))
}
