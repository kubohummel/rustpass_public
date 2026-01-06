use crate::app_state::AppState;
use crate::domain::models::user::User;
use crate::infrastructure::dtos::create_user_dto::CreateUserDto;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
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
) -> Result<Json<User>, StatusCode> {
    let client = state
        .pool
        .get()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let user = crate::infrastructure::repositories::user::create_user(user_create_dto, &client)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(user))
}
