use crate::api::errors::api_error::ApiError;
use crate::api::models::group::create_group_request::CreateGroupRequest;
use crate::api::models::group::group_response::GroupResponse;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/group/create",
    request_body = CreateGroupRequest,
    path = "/realm/{realm_id}/group/create",
    request_body = CreateGroupRequest,
    responses(
        (status = 201, body = GroupResponse),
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
    Json(group_create_dto): Json<CreateGroupRequest>,
) -> Result<Json<GroupResponse>, ApiError> {
    let group = services::group::create_group::create_group(state, group_create_dto).await?;

    Ok(Json(GroupResponse::from(group)))
}
