use crate::api::error::ApiError;
use crate::api::models::user::User;
use crate::app_state::AppState;
use crate::infrastructure::dtos::create_user_dto::CreateUserDto;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;

#[debug_handler]
pub async fn update_user_handler(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
    Json(user_update_dto): Json<CreateUserDto>,
) -> Result<Json<User>, ApiError> {
    let client = state.pool.get().await?;

    let user =
        crate::infrastructure::repositories::user::update_user(user_id, user_update_dto, &client)
            .await?;

    Ok(Json(User::from(user)))
}
