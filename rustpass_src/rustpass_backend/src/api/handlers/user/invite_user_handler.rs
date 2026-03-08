use crate::api::errors::api_error::ApiError;
use crate::api::models::user::invite_user_request::InviteUserRequest;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/user/invite",
    request_body = InviteUserRequest,
      params(
        ("realm_id" = Uuid, Path, description = "ID of the realm to invite user to")
    ),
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
    Path(_realm_id): Path<Uuid>,
    Json(data): Json<InviteUserRequest>,
) -> Result<(), ApiError> {
    services::user::invite_user::invite_user(state, data).await?;
    Ok(())
}
