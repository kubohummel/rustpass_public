use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::permission::Permission;
use crate::domain::models::permission::update_permission::UpdatePermission;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn update_permission(
    state: Arc<AppState>,
    data: UpdatePermission,
) -> Result<Permission, ApiError> {
    let client = state.pool.get().await?;

    let permission = repositories::permission::update_permission(data, &client).await?;

    Ok(permission)
}
