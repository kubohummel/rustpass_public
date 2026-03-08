use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::permission::{CreatePermission, Permission};
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn create_permission(
    state: Arc<AppState>,
    data: CreatePermission,
) -> Result<Permission, ApiError> {
    let client = state.pool.get().await?;

    let dto = CreatePermissionDto::from(data);
    let res = repositories::permission::create_permission(dto, &client).await?;
    Ok(res)
}
