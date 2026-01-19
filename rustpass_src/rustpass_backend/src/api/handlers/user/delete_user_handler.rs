use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::services;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    delete,
    path = "/user/{user_id}",
    params(("user_id" = Uuid, Path, description = "The ID of the user to retrieve", example = "")),
    responses(
        (status = 200),
        (status = 404, description = "User not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn delete_user_handler(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    services::user::delete_user::delete_user(state, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
