use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group::Group;
use crate::app_state::AppState;
use crate::infrastructure::dtos::create_group_dto::CreateGroupDto;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    put,
    path = "/group/{group_id}",
    params(("group_id" = i64, Path, description = "The ID of the group to update", example = 1)),
    request_body(content = CreateGroupDto, description = "The group data to update", content_type = "application/json"),
    responses(
        (status = 200, description = "The updated group", body = Group),
        (status = 404, description = "Group not found"),
        (status = 400, description = "Invalid input data")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn update_group_handler(
    State(state): State<Arc<AppState>>,
    Path(group_id): Path<i64>,
    Json(group_update_dto): Json<CreateGroupDto>,
) -> Result<Json<Group>, ApiError> {
    let client = state.pool.get().await?;

    let group = crate::infrastructure::repositories::group::update_group(
        group_id,
        group_update_dto,
        &client,
    )
    .await?;

    Ok(Json(Group::from(group)))
}
