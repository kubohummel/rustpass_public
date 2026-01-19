use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group::Group;
use crate::app_state::AppState;
use crate::infrastructure::dtos::create_group_dto::CreateGroupDto;
use crate::infrastructure::repositories::group::update_group;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}/group/{group_id}",
    request_body(content = CreateGroupDto, description = "The group data to update", content_type = "application/json"),
    responses(
        (status = 200, description = "The updated group", body = Group),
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
    Path((_realm_id, group_id)): Path<(i64, i64)>,
    Json(group_update_dto): Json<CreateGroupDto>,
) -> Result<Json<Group>, ApiError> {
    let client = state.pool.get().await?;

    let group = update_group(group_id, group_update_dto, &client).await?;

    Ok(Json(Group::from(group)))
}
