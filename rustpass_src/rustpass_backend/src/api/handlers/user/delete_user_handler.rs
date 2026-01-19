use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::infrastructure::repositories::user::delete_user;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}/user/{user_id}",
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to delete user for"),
        ("user_id" = i64, Path, description = "The ID of the user to retrieve", example = 1)),
    responses(
        (status = 200),
        (status = 404, description = "User not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn delete_user_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, user_id)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    delete_user(user_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
