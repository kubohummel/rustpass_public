use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::services;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}/group/{group_id}",
    params(("group_id" = Uuid, Path, description = "The ID of the group to delete", example = "")),
    responses(
        (status = 204, description = "Group deleted successfully"),
        (status = 404, description = "Group not found")
    ),
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to delete group for"),
        ("group_id" = i64, Path, description = "The ID of the group to delete", example = 1)    ),
    tag = "group"
)]
#[debug_handler]
pub async fn delete_group_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, group_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    services::group::delete_group::delete_group(state, group_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
