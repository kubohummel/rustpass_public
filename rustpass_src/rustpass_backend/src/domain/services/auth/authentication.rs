use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::jwt::validate_jwt::validate_jwt;
use axum::{extract::FromRequestParts, http::request::Parts};
use std::sync::Arc;

#[allow(dead_code)]
pub struct AuthenticatedUser {
    pub id: String,
}

impl FromRequestParts<Arc<AppState>> for AuthenticatedUser {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AuthError::WrongCredentials)?;

        let claims = validate_jwt(token, &state.cfg.jwt_secret.clone().into_bytes()).await?;

        Ok(AuthenticatedUser { id: claims.sub })
    }
}
