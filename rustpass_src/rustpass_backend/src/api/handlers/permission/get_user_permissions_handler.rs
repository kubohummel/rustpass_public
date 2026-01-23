use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::user_permission::UserPermission;
use crate::infrastructure::repositories::user_permission;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/user/{user_id}/permission",
    responses(
        (status = 200, body = Vec<UserPermission>, description = "List of user permissions"),
        (status = 404, description = "User not found")
    ),
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("user_id" = Uuid, Path, description = "ID of the user")
    ),
    tag = "user_permission"
)]
#[debug_handler]
pub async fn get_user_permissions_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<UserPermission>>, ApiError> {
    let client = state.pool.get().await?;

    let permissions = user_permission::get_user_permissions(user_id, &client).await?;

    Ok(Json(permissions))
}
