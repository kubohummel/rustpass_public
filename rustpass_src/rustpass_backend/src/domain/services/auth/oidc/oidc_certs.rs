use crate::app_state::AppState;
use crate::domain::errors::oidc_error::OidcError;
use axum::Json;
use std::sync::Arc;
use jsonwebtoken::jwk::JwkSet;
use uuid::Uuid;
use crate::domain::services::auth::oidc::rsa_pem_to_jwk::rsa_pem_to_jwk;

pub async fn oidc_certs(
    state: Arc<AppState>,
    realm_id: Uuid,
) -> Result<Json<JwkSet>, OidcError> {
    //todo validate realm?
    let jwk = rsa_pem_to_jwk(&state.cfg.jwt_kid, &state.cfg.rsa_public_key_pem)?;
    Ok(Json(JwkSet { keys: vec![jwk] }))
}
