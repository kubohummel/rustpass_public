use std::sync::Arc;
use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::repositories::permission::*;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;

#[utoipa::path(
    get,
    path = "/permission/{permission_id}",
    responses(
        (status = 200, body = Permission),
        (status = 404, description = "Permission not found")
    ),
    params(
        ("permission_id" = i64, Path, description = "ID of the permission to retrieve")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn get_permission_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path(permission_id): Path<i64>,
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
