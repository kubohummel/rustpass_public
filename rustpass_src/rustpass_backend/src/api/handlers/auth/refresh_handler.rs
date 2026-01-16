use std::sync::Arc;
use axum::{Json, extract::State};
use axum_macros::debug_handler;

use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::{AuthResult, RefreshRequest};
use crate::app_state::AppState;
use crate::domain::auth::refresh_user::refresh_user;

#[debug_handler]
pub async fn refresh_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RefreshRequest>,
) -> Result<AuthResult, ApiError> {
    Ok(refresh_user(state, req).await?)
}
