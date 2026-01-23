use crate::api::models::protocol::oidc_auth_response::OidcAuthResponse;
use crate::app_state::AppState;
use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::sso::auth_query::OidcAuthQuery;
use crate::domain::services::auth::oidc::oidc_auth::oidc_auth;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::Response;
use std::sync::Arc;
use tower_cookies::Cookies;
use uuid::Uuid;

pub async fn oidc_auth_handler(
    State(state): State<Arc<AppState>>,
    cookies: Cookies,
    Path(realm_id): Path<Uuid>,
    Query(query): Query<OidcAuthQuery>,
) -> Result<Json<OidcAuthResponse>, OidcError> {
    let response = oidc_auth(state, cookies, realm_id, query).await?;

    Ok(response)
}
