use crate::api::errors::api_error::ApiError;
use crate::api::models::user::user::User;
use crate::app_state::AppState;
use crate::infrastructure::dtos::user::create_user_dto::CreateUserDto;
use crate::infrastructure::repositories::user::update_user;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}/user/{user_id}",
    params(
        ("realm_id" = i64, Path, description = "ID of the realm to update user for"),
        ("user_id" = i64, Path, description = "The ID of the user to update", example = 1)
    ),
    request_body(content = CreateUserDto, description = "The user data to update", content_type = "application/json"),
    responses(
        (status = 200, description = "The updated user", body = User),
        (status = 404, description = "User not found"),
        (status = 400, description = "Invalid input data")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn update_user_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, user_id)): Path<(i64, i64)>,
    Json(user_update_dto): Json<CreateUserDto>,
) -> Result<Json<User>, ApiError> {
    let client = state.pool.get().await?;

    let user = update_user(user_id, user_update_dto, &client).await?;

    Ok(Json(User::from(user)))
}
