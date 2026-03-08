use crate::api::errors::api_error::ApiError;
use crate::api::models::user::user::UserResponse;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/user",
    params(("realm_id" = Uuid, Path, description = "The ID of the realm to retrieve users from", example = 1)),
    responses(
        (status = 200, description = "List of user in the specified realm", body = [UserResponse]),
        (status = 404, description = "Realm not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn get_users_by_realm_handler(
    Path(realm_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<UserResponse>>, ApiError> {
    let users = services::user::get_users_by_realm::get_users_by_realm(state, realm_id).await?;

    let users = users.into_iter().map(UserResponse::from).collect();

    Ok(Json(users))
}
