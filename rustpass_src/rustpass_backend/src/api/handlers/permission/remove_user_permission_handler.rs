use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::infrastructure::repositories::user_permission;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}/user/{user_id}/permission/{permission_id}",
    responses(
        (status = 204, description = "Permission removed from user"),
        (status = 404, description = "User or permission not found")
    ),
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("user_id" = Uuid, Path, description = "ID of the user"),
        ("permission_id" = Uuid, Path, description = "ID of the permission to remove")
    ),
    tag = "user_permission"
)]
#[debug_handler]
pub async fn remove_user_permission_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, user_id, permission_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<(), ApiError> {
    let client = state.pool.get().await?;

    // Check if permission exists
    if user_permission::get_user_permission(user_id, permission_id, &client)
        .await?
        .is_none()
    {
        return Err(ApiError::NotFound(format!(
            "User permission not found for user {} and permission {}",
            user_id, permission_id
        )));
    }

    user_permission::delete_user_permission(user_id, permission_id, &client).await?;
    Ok(())
}
