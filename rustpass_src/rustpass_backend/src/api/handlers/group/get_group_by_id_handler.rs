use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group_response::GroupResponse;
use crate::app_state::AppState;
use crate::domain::errors::group_error::GroupError;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/group/{group_id}",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm to retrieve group for"),
        ("group_id" = Uuid, Path, description = "The ID of the group to retrieve", example = 1)
    ),
    responses(
        (status = 200, body = GroupResponse),
        (status = 404, description = "Group not found")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn get_group_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, group_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<GroupResponse>, ApiError> {
    let group = services::group::get_group_by_id::get_group_by_id(state, group_id)
        .await?
        .ok_or(GroupError::GroupNotFound)?;

    Ok(Json(GroupResponse::from(group)))
}
