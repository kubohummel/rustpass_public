use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::infrastructure::repositories::permission::delete_permission;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    delete,
    path = "/permission/delete/{permission_id}",
    params(
        ("permission_id" = Uuid, Path, description = "ID of the permission to delete", example = "")
    ),
    responses(
        (status = 204, description = "Permission deleted successfully"),
        (status = 404, description = "Permission not found")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn delete_permission_handler(
    State(state): State<Arc<AppState>>,
    Path(permission_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    delete_permission(permission_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
