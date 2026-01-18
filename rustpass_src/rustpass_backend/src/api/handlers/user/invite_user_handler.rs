use crate::api::errors::api_error::ApiError;
use crate::api::models::user::invite_user_request::InviteUserRequest;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/user/invite",
    request_body = InviteUserRequest,
    responses(
        (status = 200, description = "User invited successfully"),
        (status = 400, description = "Bad Request", body = ApiError),
        (status = 409, description = "User already exists", body = ApiError),
        (status = 500, description = "Internal Server Error", body = ApiError),
    ),
    tag = "user",
    security(
        ("bearer_auth" = [])
    )
)]
#[debug_handler]
pub async fn invite_user_handler(
    State(state): State<Arc<AppState>>,
    Json(data): Json<InviteUserRequest>,
) -> Result<(), ApiError> {
    services::user::invite_user::invite_user(state, data).await?;
    Ok(())
}
