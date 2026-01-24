use axum::{
    Json,
    extract::{Query, State},
};
use axum_macros::debug_handler;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_cookies::Cookies;

use crate::{
    api::models::auth::oidc_login_payload::OidcLoginPayload,
    app_state::AppState,
    domain::{
        errors::oidc_error::OidcError,
        services::auth::oidc::oidc_login::{OidcLoginResult, oidc_login},
    },
};

#[derive(Deserialize)]
pub struct OidcLoginQuery {
    pub code: String,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum OidcLoginResponseType {
    MfaRequired {
        mfa_session_token: String,
        masked_email: String,
    },
    Success(OidcLoginResponse),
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
) -> Result<Json<OidcLoginResponseType>, OidcError> {
    let result = oidc_login(state, query.code, payload).await?;

    match result {
        OidcLoginResult::MfaRequired {
            mfa_session_token,
            masked_email,
        } => Ok(Json(OidcLoginResponseType::MfaRequired {
            mfa_session_token,
            masked_email,
        })),
        OidcLoginResult::Success {
            redirect_uri,
            cookie,
        } => {
            cookies.add(cookie);
            Ok(Json(OidcLoginResponseType::Success(OidcLoginResponse {
                redirect_to: redirect_uri,
            })))
        }
    }
}
