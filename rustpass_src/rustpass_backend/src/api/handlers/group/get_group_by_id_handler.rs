use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group::Group;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/group/{group_id}",
    params(("group_id" = i64, Path, description = "The ID of the group to retrieve", example = 1)),
    responses(
        (status = 200, body = Group),
        (status = 404, description = "Group not found")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn get_group_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path(group_id): Path<i64>,
) -> Result<Json<Group>, ApiError> {
    let client = state.pool.get().await?;

    let group = crate::infrastructure::repositories::group::get_group(group_id, &client).await?;

    match group {
        Some(group) => Ok(Json(Group::from(group))),
        None => Err(ApiError::NotFound(format!(
            "Group with id {} not found",
            group_id
        ))),
    }
}
