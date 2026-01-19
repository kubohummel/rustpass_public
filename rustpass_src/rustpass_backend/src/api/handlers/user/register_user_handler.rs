use crate::api::errors::api_error::ApiError;
use crate::api::models::user::register_user_request::RegisterUserRequest;
use crate::api::models::user::register_user_response::RegisterUserResponse;
use crate::app_state::AppState;
use crate::domain::services::user;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/user/register",
    request_body = RegisterUserRequest,
    responses(
        (status = 200, description = "User registered successfully", body = RegisterUserResponse),
        (status = 400, description = "Bad Request", body = ApiError),
        (status = 500, description = "Internal Server Error", body = ApiError)
    ),
     params(
        ("realm_id" = i64, Path, description = "ID of the realm to register user for")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn register_user_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<i64>,
    Json(user_data): Json<RegisterUserRequest>,
) -> Result<Json<RegisterUserResponse>, ApiError> {
    let user = user::register_user::register_user(state, user_data).await?;
    Ok(Json(user))
}
