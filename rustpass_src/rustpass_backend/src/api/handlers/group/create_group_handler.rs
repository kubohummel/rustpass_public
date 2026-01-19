use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group::Group;
use crate::app_state::AppState;
use crate::infrastructure::dtos::create_group_dto::CreateGroupDto;
use crate::infrastructure::repositories::group::create_group;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/group/create",
    request_body = CreateGroupDto,
    responses(
        (status = 201, body = Group),
        (status = 400, description = "Invalid input data")
    ),
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to create group for")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn create_group_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<i64>,
    Json(group_create_dto): Json<CreateGroupDto>,
) -> Result<Json<Group>, ApiError> {
    let client = state.pool.get().await?;

    let group = create_group(group_create_dto, &client).await?;

    Ok(Json(Group::from(group)))
}
