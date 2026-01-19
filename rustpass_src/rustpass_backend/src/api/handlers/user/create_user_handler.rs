use crate::api::errors::api_error::ApiError;
use crate::api::models::user::user::User;
use crate::app_state::AppState;
use crate::infrastructure::dtos::user::create_user_dto::CreateUserDto;
use crate::infrastructure::repositories::user::create_user;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/user/create",
    request_body = CreateUserDto,
    responses(
        (status = 200, body = User),
        (status = 404, description = "User not found")
    ),
     params(
        ("realm_id" = i64, Path, description = "ID of the realm to create user for")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn create_user_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<i64>,
    Json(user_create_dto): Json<CreateUserDto>,
) -> Result<Json<User>, ApiError> {
    let client = state.pool.get().await?;

    let user = create_user(user_create_dto, &client).await?;

    Ok(Json(User::from(user)))
}
