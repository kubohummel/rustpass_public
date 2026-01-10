use crate::api::error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::repositories::permission::*;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[debug_handler]
pub async fn get_permission_by_id_handler(
    State(state): State<AppState>,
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
