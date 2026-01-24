use crate::api::errors::api_error::ApiError;
use crate::api::models::permission::assign_user_permission_request::AssignUserPermissionRequest;
use crate::app_state::AppState;
use crate::domain::models::user_permission::UserPermission;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use crate::infrastructure::repositories::user_permission;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/user/{user_id}/permission",
    request_body = AssignUserPermissionRequest,
    responses(
        (status = 201, body = UserPermission, description = "Permission assigned to user"),
        (status = 404, description = "User or permission not found"),
        (status = 409, description = "User already has this permission")
    ),
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("user_id" = Uuid, Path, description = "ID of the user to assign permission to")
    ),
    tag = "user_permission"
)]
#[debug_handler]
pub async fn assign_user_permission_handler(
    State(state): State<Arc<AppState>>,
    user: AuthenticatedUser,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssignUserPermissionRequest>,
) -> Result<Json<UserPermission>, ApiError> {
    let client = state.pool.get().await?;

    // Check if user permission already exists
    if (user_permission::get_user_permission(user_id, request.permission_id, &client).await?)
        .is_some()
    {
        return Err(ApiError::ConflictError(
            "User already has this permission".to_string(),
        ));
    }
    println!("User permission assigned to user: {}", user.id);

    let create_permission = UserPermission {
        user_id,
        permission_id: request.permission_id,
        created_by: user.id,
    };

    let user_perm = user_permission::assign_user_permission(create_permission, &client).await?;
    Ok(Json(user_perm))
}
