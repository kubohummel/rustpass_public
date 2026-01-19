use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group::Group;
use crate::app_state::AppState;
use crate::infrastructure::repositories::group::get_group;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/group/{group_id}",
    responses(
        (status = 200, body = Group),
        (status = 404, description = "Group not found")
    ),
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to retrieve group for"),
        ("group_id" = i64, Path, description = "The ID of the group to retrieve", example = 1)
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn get_group_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, group_id)): Path<(i64, i64)>,
) -> Result<Json<Group>, ApiError> {
    let client = state.pool.get().await?;

    let group = get_group(group_id, &client).await?;

    match group {
        Some(group) => Ok(Json(Group::from(group))),
        None => Err(ApiError::NotFound(format!(
            "Group with id {} not found",
            group_id
        ))),
    }
}
