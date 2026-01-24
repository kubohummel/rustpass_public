use axum::{
    Json,
    extract::{State},
};
use axum_macros::debug_handler;
use std::sync::Arc;
use axum::extract::Path;
use jsonwebtoken::jwk::JwkSet;
use uuid::Uuid;
use crate::{
    app_state::AppState,
    domain::{errors::oidc_error::OidcError},
};
use crate::domain::services::auth::oidc::oidc_certs::oidc_certs;


#[debug_handler]
pub async fn oidc_certs_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<JwkSet>, OidcError> {
    let result = oidc_certs(state, realm_id).await?;
    Ok(result)
}
