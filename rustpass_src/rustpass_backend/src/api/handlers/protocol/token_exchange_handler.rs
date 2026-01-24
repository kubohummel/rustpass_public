use axum::{Json, extract::State, response::IntoResponse};
use axum_macros::debug_handler;
use std::sync::Arc;

use crate::api::errors::api_error::ApiError;
use crate::api::models::protocol::token_exchange::{TokenExchangeRequest, TokenExchangeResponse};
use crate::app_state::AppState;
use crate::domain::services::auth::exchange_auth_code::exchange_auth_code;

#[utoipa::path(
    post,
    path = "/token",
    request_body = TokenExchangeRequest,
    responses(
        (status = 200, description = "Token exchanged successfully", body = TokenExchangeResponse),
        (status = 401, description = "Invalid or expired authorization code"),
        (status = 500, description = "Internal server error"),
    ),
    tag = "protocol"
)]
#[debug_handler]
pub async fn token_exchange_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TokenExchangeRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let response = exchange_auth_code(state, req).await?;

    Ok((axum::http::StatusCode::OK, Json(response)))
}
