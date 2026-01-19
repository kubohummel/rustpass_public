use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use crate::infrastructure::repositories::permission::create_permission;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/permission/create",
    request_body = CreatePermissionDto,
    responses(
        (status = 200, body = Permission),
        (status = 404, description = "permission not found")
    ),
     params(
        ("realm_id" = i64, Path, description = "ID of the realm to create permissions for")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn create_permission_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<i64>,
    Json(permission_create_dto): Json<CreatePermissionDto>,
) -> Result<Json<Permission>, ApiError> {
    let client = state.pool.get().await?;

    let permission = create_permission(permission_create_dto, &client).await?;

    Ok(Json(permission))
}
