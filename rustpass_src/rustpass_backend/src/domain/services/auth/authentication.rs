use crate::app_state::AppState;
use crate::domain::enums::roles::UserRole;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::auth::jwt::validate_jwt::validate_jwt;
use crate::domain::services::redis::redis_keys;
use axum::{extract::FromRequestParts, http::request::Parts};
use redis::AsyncCommands;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AuthenticatedUser {
    pub id: Uuid,
    pub role: UserRole,
    pub realm_id: Uuid,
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

        let user = AuthenticatedUser {
            id: claims.sub,
            role: claims.role,
            realm_id: claims.realm_id,
        };
        parts.extensions.insert(user.clone());

        Ok(user)
    }
}
