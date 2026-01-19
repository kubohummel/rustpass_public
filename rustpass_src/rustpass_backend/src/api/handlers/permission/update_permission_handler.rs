use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use crate::infrastructure::repositories::permission::update_permission;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}/permission/update/{permission_id}",
    request_body = CreatePermissionDto,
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
    Json(permission_update_dto): Json<CreatePermissionDto>,
) -> Result<Json<Permission>, ApiError> {
    let client = state.pool.get().await?;

    let permission = update_permission(permission_id, permission_update_dto, &client).await?;

    Ok(Json(permission))
}
