use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::repositories::permission::*;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/permission/{permission_id}",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm the permission belongs to"),
        ("permission_id" = Uuid, Path, description = "ID of the permission to retrieve")
    ),
    responses(
        (status = 200, body = Permission),
        (status = 404, description = "Permission not found")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn get_permission_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Permission>, ApiError> {
    let client = state.pool.get().await?;

    let permission = get_permission(permission_id, &client).await?;

    match permission {
        Some(permission) => Ok(Json(permission)),
        None => Err(ApiError::NotFound(format!(
            "Permission with id {} not found",
            permission_id
        ))),
    }
}
