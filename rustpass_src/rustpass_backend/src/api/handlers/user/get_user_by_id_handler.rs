use crate::api::errors::api_error::ApiError;
use crate::api::models::user::user::User;
use crate::app_state::AppState;
use crate::infrastructure::repositories::user::get_user;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/user/{user_id}",
    params(("user_id" = i64, Path, description = "The ID of the user to retrieve", example = 1)),
    responses(
        (status = 200, body = User),
        (status = 404, description = "User not found")
    ),
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to retrieve user for")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn get_user_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, user_id)): Path<(i64, i64)>,
) -> Result<Json<User>, ApiError> {
    let client = state.pool.get().await?;

    let user = get_user(user_id, &client).await?;

    match user {
        Some(user) => Ok(Json(User::from(user))),
        None => Err(ApiError::NotFound(format!(
            "User with id {} not found",
            user_id
        ))),
    }
}
