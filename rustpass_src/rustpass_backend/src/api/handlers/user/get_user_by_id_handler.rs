use crate::api::error::ApiError;
use crate::api::models::user::User;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;

#[debug_handler]
pub async fn get_user_by_id_handler(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> Result<Json<User>, ApiError> {
    let client = state.pool.get().await?;

    let user = crate::infrastructure::repositories::user::get_user(user_id, &client).await?;

    match user {
        Some(user) => Ok(Json(User::from(user))),
        None => Err(ApiError::NotFound(format!(
            "User with id {} not found",
            user_id
        ))),
    }
}
