use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::token_exchange::{TokenExchangeRequest, TokenExchangeResponse};
use crate::app_state::AppState;
use crate::domain::services::redis::redis_keys;
use redis::AsyncCommands;
use std::sync::Arc;

pub async fn exchange_auth_code(
    state: Arc<AppState>,
    req: TokenExchangeRequest,
) -> Result<TokenExchangeResponse, ApiError> {
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let auth_code = req.auth_code;
    let key = redis_keys::auth_code_key(&auth_code);

    let token = redis_conn.get(key).await?;

    match token {
        Some(jwt) => Ok(TokenExchangeResponse { token: jwt }),
        None => Err(ApiError::InvalidAuthCode),
    }
}
