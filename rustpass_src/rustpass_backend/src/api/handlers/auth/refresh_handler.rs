use axum::{Json, extract::State};
use axum_macros::debug_handler;
use std::sync::Arc;

use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::auth::{AuthResult, RefreshRequest};
use crate::app_state::AppState;
use crate::domain::services::auth::refresh_user::refresh_admin;

#[utoipa::path(
    post,
    path = "/auth/refresh",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Successfully refreshed JWT", body = AuthResult),
        (status = 401, description = "Unauthorized", body = ApiError),
        (status = 500, description = "Internal Server Error", body = ApiError),
    ),
    tag = "auth"
)]
#[debug_handler]
pub async fn refresh_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RefreshRequest>,
) -> Result<AuthResult, ApiError> {
    Ok(refresh_admin(state, req).await?)
}
