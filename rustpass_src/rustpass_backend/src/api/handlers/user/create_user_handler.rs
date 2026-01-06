use crate::api::error::ApiError;
use crate::api::models::user::User;
use crate::app_state::AppState;
use crate::infrastructure::dtos::create_user_dto::CreateUserDto;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;

#[utoipa::path(
    post,
    path = "/user/create",
    request_body = CreateUserDto,
    responses(
        (status = 200, body = User),
        (status = 404, description = "User not found")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn create_user_handler(
    State(state): State<AppState>,
    Json(user_create_dto): Json<CreateUserDto>,
) -> Result<Json<User>, ApiError> {
    let client = state.pool.get().await?;

    let user =
        crate::infrastructure::repositories::user::create_user(user_create_dto, &client).await?;

    Ok(Json(User::from(user)))
}
