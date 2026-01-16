use crate::api::errors::api_error::ApiError;
use crate::api::models::group::group::Group;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/group/realm/{realm_id}",
    params(("realm_id" = i64, Path, description = "The ID of the realm to retrieve group from", example = 1)),
    responses(
        (status = 200, description = "List of group in the specified realm", body = [Group]),
        (status = 404, description = "Realm not found")
    ),
    tag = "group"
)]
#[debug_handler]
pub async fn get_groups_by_realm_handler(
    Path(realm_id): Path<i64>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Group>>, ApiError> {
    let client = state.pool.get().await?;

    let groups =
        crate::infrastructure::repositories::group::get_groups_by_realm(realm_id, &client).await?;

    let groups: Vec<Group> = groups.into_iter().map(Group::from).collect();

    Ok(Json(groups))
}
