use crate::api::error::ApiError;
use crate::app_state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[debug_handler]
pub async fn delete_user_handler(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    crate::infrastructure::repositories::user::delete_user(user_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
