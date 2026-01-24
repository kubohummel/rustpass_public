use crate::api::models::protocol::token_request::TokenRequest;
use crate::api::models::protocol::token_response::TokenResponse;
use crate::app_state::AppState;
use crate::domain::errors::oidc_error::OidcError;
use crate::domain::services::auth::oidc::oidc_token::oidc_token;
use axum::extract::Path;
use axum::{Json, extract::State, response::IntoResponse};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[debug_handler]
pub async fn oidc_token_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<Uuid>,
    Json(req): Json<TokenRequest>,
) -> Result<Json<TokenResponse>, OidcError> {
    let response = oidc_token(state, req, realm_id).await?;

    Ok(response)
}
