use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group_response::GroupResponse;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/group",
    params(("realm_id" = Uuid, Path, description = "The ID of the realm to retrieve groups from", example = "")),
    responses(
        (status = 200, description = "List of groups in the specified realm", body = [GroupResponse]),
        (status = 404, description = "Realm not found")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn get_groups_by_realm_handler(
    Path(realm_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<GroupResponse>>, ApiError> {
    let groups = services::group::get_groups_by_realm::get_groups_by_realm(state, realm_id).await?;

    let groups = groups.into_iter().map(GroupResponse::from).collect();

    Ok(Json(groups))
}
