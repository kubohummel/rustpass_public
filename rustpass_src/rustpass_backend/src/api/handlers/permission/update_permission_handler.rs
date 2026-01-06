use crate::api::error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use crate::infrastructure::repositories::permission::update_permission;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;

#[debug_handler]
pub async fn update_permission_handler(
    State(state): State<AppState>,
    Path(permission_id): Path<i64>,
    Json(permission_update_dto): Json<CreatePermissionDto>,
) -> Result<Json<Permission>, ApiError> {
    let client = state.pool.get().await?;

    let permission = update_permission(permission_id, permission_update_dto, &client).await?;

    Ok(Json(Permission::from(permission)))
}
