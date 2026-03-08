use crate::api::errors::api_error::ApiError;
use crate::api::models::user::user::UserResponse;
use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/user/{user_id}",
    params(
        ("user_id" = Uuid, Path, description = "The ID of the user to retrieve", example = ""),
        ("realm_id" = Uuid, Path, description = "ID of the realm to retrieve user for", example = "")
    ),
    responses(
        (status = 200, body = UserResponse),
        (status = 404, description = "User not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn get_user_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<UserResponse>, ApiError> {
    let user = services::user::get_user_by_id::get_user_by_id(state, user_id)
        .await?
        .ok_or(UserError::UserNotFound)?;

    Ok(Json(UserResponse::from(user)))
}
