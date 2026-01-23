use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::token_exchange::{TokenExchangeRequest, TokenExchangeResponse};
use crate::app_state::AppState;
use std::sync::Arc;
use crate::infrastructure::error::redis::RedisError;
use crate::infrastructure::redis::get_jwt_with_auth_code::get_jwt_with_auth_code;

pub async fn exchange_auth_code(
    state: Arc<AppState>,
    req: TokenExchangeRequest,
) -> Result<TokenExchangeResponse, ApiError> {
    let redis_client = &state.redis_client;

    let auth_code = req.auth_code;

    let token = get_jwt_with_auth_code(redis_client, &auth_code)
        .await
        .map_err(|e| ApiError::RedisError(e))?;

    match token {
        Some(jwt) => Ok(TokenExchangeResponse { token: jwt }),
        None => Err(ApiError::RedisError(RedisError::InviteNotFound)),
    }
}
