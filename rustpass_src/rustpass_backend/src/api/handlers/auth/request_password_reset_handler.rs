use axum::{Json, extract::State};
use axum_macros::debug_handler;
use std::sync::Arc;

use crate::api::models::auth::password_reset::{
    RequestPasswordResetRequest, RequestPasswordResetResponse,
};
use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::request_password_reset::request_password_reset;

#[utoipa::path(
    post,
    path = "/auth/request-password-reset",
    request_body = RequestPasswordResetRequest,
    responses(
        (status = 200, description = "Password reset email sent", body = RequestPasswordResetResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error"),
    ),
    tag = "auth"
)]
#[debug_handler]
pub async fn request_password_reset_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RequestPasswordResetRequest>,
) -> Result<Json<RequestPasswordResetResponse>, AuthError> {
    request_password_reset(payload.email, payload.return_to, state).await?;

    Ok(Json(RequestPasswordResetResponse {
        message: "If the email exists, a password reset link has been sent".to_string(),
    }))
}
