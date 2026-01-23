use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::logout_request::LogoutRequest;
use crate::app_state::AppState;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use crate::domain::services::auth::logout::logout_admin;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum_macros::debug_handler;
use serde_json::json;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/auth/logout",
    request_body = LogoutRequest,
    responses(
        (status = 200, description = "User logged out successfully", body = Object, example = json!({"status": "success"})),
        (status = 400, description = "Invalid request payload"),
        (status = 401, description = "Authentication failed"),
        (status = 500, description = "Internal server error"),
    ),
    tag = "auth"
)]
#[debug_handler]
pub async fn logout_admin_handler(
    State(state): State<Arc<AppState>>,
    user: AuthenticatedUser,
    Json(payload): Json<LogoutRequest>,
) -> Result<impl IntoResponse, ApiError> {
    logout_admin(state, user.id, &payload.refresh_token).await?;

    Ok((
        StatusCode::OK,
        Json(json!({ "status": "success", "message": "Logged out from all devices" })),
    ))
}
