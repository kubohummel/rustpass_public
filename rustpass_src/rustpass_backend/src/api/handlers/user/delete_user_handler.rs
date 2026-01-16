use std::sync::Arc;
use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[utoipa::path(
    delete,
    path = "/user/{user_id}",
    params(("user_id" = i64, Path, description = "The ID of the user to retrieve", example = 1)),
    responses(
        (status = 200),
        (status = 404, description = "User not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn delete_user_handler(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    crate::infrastructure::repositories::user::delete_user(user_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
