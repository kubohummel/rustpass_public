use axum::{Json, extract::State};
use axum_macros::debug_handler;
use std::sync::Arc;

use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::auth::{AuthResult, MfaVerifyRequest};
use crate::app_state::AppState;
use crate::domain::services::auth::mfa::login_with_mfa;

#[utoipa::path(
    post,
    path = "/auth/mfa/verify",
    request_body = MfaVerifyRequest,
    responses(
        (status = 200, description = "MFA verification successful", body = AuthResult),
        (status = 400, description = "Invalid request payload"),
        (status = 401, description = "Invalid or expired code"),
        (status = 500, description = "Internal server error"),
    ),
    tag = "auth"
)]
#[debug_handler]
pub async fn verify_mfa_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<MfaVerifyRequest>,
) -> Result<Json<AuthResult>, ApiError> {
    let result = login_with_mfa(payload, state).await?;
    Ok(Json(result))
}
