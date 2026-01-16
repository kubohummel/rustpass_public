use std::sync::Arc;
use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use crate::infrastructure::repositories::permission::create_permission;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;

#[utoipa::path(
    post,
    path = "/permission/create",
    request_body = CreatePermissionDto,
    responses(
        (status = 200, body = Permission),
        (status = 404, description = "permission not found")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn create_permission_handler(
    State(state): State<Arc<AppState>>,
    Json(permission_create_dto): Json<CreatePermissionDto>,
) -> Result<Json<Permission>, ApiError> {
    let client = state.pool.get().await?;

    let permission = create_permission(permission_create_dto, &client).await?;

    Ok(Json(permission))
}
