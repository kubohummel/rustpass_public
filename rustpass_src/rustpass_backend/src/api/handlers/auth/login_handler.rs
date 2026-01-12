use axum::{Json, extract::State};
use axum_macros::debug_handler;

use crate::api::errors::api_error::ApiError;
use crate::api::models::login_result::LoginResult;
use crate::domain::auth::login_user::login_user;
use crate::{api::models::auth::LoginRequest, app_state::AppState};

#[debug_handler]
pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<LoginResult, ApiError> {
    Ok(login_user(payload, state).await?)
}
