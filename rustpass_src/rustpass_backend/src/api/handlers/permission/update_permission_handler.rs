use crate::api::errors::api_error::ApiError;
use crate::api::models::permission::update_permission_request::UpdatePermissionRequest;
use crate::app_state::AppState;
use crate::domain::models::permission::permission::Permission;
use crate::domain::models::permission::update_permission::UpdatePermission;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}/permission/update/{permission_id}",
    request_body = UpdatePermissionRequest,
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm to update permissions for"),
        ("permission_id" = Uuid, Path, description = "ID of the permission to update")
    ),
    responses(
        (status = 200, body = Permission),
        (status = 404, description = "Permission not found")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn update_permission_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, permission_id)): Path<(Uuid, Uuid)>,
    Json(data): Json<UpdatePermissionRequest>,
) -> Result<Json<Permission>, ApiError> {
    let update = UpdatePermission::from(data, permission_id);

    let permission =
        services::permission::update_permission::update_permission(state, update).await?;

    Ok(Json(permission))
}
