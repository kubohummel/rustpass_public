use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    delete,
    path = "/group/{group_id}",
    params(("group_id" = i64, Path, description = "The ID of the group to delete", example = 1)),
    responses(
        (status = 204, description = "Group deleted successfully"),
        (status = 404, description = "Group not found")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn delete_group_handler(
    State(state): State<Arc<AppState>>,
    Path(group_id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    crate::infrastructure::repositories::group::delete_group(group_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
