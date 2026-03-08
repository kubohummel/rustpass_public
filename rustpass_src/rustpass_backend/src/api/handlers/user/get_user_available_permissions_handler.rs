use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::permission_with_assignment::PermissionWithAssignment;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/user/{user_id}/available-permissions",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm", example = ""),
        ("user_id" = Uuid, Path, description = "ID of the user to get available permissions for", example = "")
    ),
    responses(
        (status = 200, description = "List of all permissions in the realm with client details and assignment status", body = [PermissionWithAssignment]),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn get_user_available_permissions_handler(
    State(state): State<Arc<AppState>>,
    Path((realm_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<PermissionWithAssignment>>, ApiError> {
    let permissions =
        services::user::get_user_available_permissions::get_user_available_permissions(
            state, realm_id, user_id,
        )
        .await?;

    Ok(Json(permissions))
}
