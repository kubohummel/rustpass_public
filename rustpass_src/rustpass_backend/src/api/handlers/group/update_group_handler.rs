use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group_response::GroupResponse;
use crate::api::models::group::update_group_request::UpdateGroupRequest;
use crate::app_state::AppState;
use crate::domain::services;
use crate::infrastructure::dtos::group::update_group_dto::UpdateGroupDto;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}/group/{group_id}",
    request_body(content = UpdateGroupRequest, description = "The group data to update", content_type = "application/json"),
    responses(
        (status = 200, description = "The updated group", body = GroupResponse),
        (status = 404, description = "Group not found"),
        (status = 400, description = "Invalid input data")
    ),
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to retrieve group from"),
        ("group_id" = i64, Path, description = "The ID of the group to update", example = 1),
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn update_group_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, group_id)): Path<(Uuid, Uuid)>,
    Json(group_update_dto): Json<UpdateGroupRequest>,
) -> Result<Json<GroupResponse>, ApiError> {
    let update_group = UpdateGroupDto::from(group_update_dto, group_id);

    let group = services::group::update_group::update_group(state, update_group).await?;

    Ok(Json(GroupResponse::from(group)))
}
