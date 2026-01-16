use std::sync::Arc;
use axum::{Json, extract::State};
use axum_macros::debug_handler;

use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::AuthResult;
use crate::domain::auth::login_user::login_user;
use crate::{api::models::auth::LoginRequest, app_state::AppState};

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "User logged in successfully", body = AuthResult),
        (status = 400, description = "Invalid request payload"),
        (status = 401, description = "Authentication failed"),
        (status = 500, description = "Internal server error"),
    ),
    tag = "auth"
)]
#[debug_handler]
pub async fn login_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<AuthResult, ApiError> {
    Ok(login_user(payload, state).await?)
}
