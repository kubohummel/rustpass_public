use crate::api::error::ApiError;
use crate::app_state::AppState;
use crate::infrastructure::repositories::permission::delete_permission;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[debug_handler]
pub async fn delete_permission_handler(
    State(state): State<AppState>,
    Path(permission_id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    delete_permission(permission_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
