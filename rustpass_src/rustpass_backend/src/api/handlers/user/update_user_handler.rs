use crate::app_state::AppState;
use crate::domain::models::user::User;
use crate::infrastructure::dtos::create_user_dto::CreateUserDto;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[debug_handler]
pub async fn update_user_handler(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
    Json(user_update_dto): Json<CreateUserDto>,
) -> Result<Json<User>, StatusCode> {
    let client = state
        .pool
        .get()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let user =
        crate::infrastructure::repositories::user::update_user(user_id, user_update_dto, &client)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(user))
}
