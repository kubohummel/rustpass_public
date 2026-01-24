use crate::app_state::AppState;
use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::oidc::auth_query::OidcAuthQuery;
use crate::domain::models::oidc::prompt::Prompt;
use crate::domain::models::oidc::validated_auth::ValidatedOidcAuth;
use crate::domain::services::auth::oidc::parse_scopes::parse_scopes;
use crate::domain::services::auth::oidc::pkce::validate_pkce::validate_pkce;
use crate::domain::services::auth::oidc::validate_redirect_uri::validate_redirect_uri;
use std::sync::Arc;
use uuid::Uuid;

pub async fn validate_authorize_request(
    state: Arc<AppState>,
    realm_id: Uuid,
    q: OidcAuthQuery,
) -> Result<ValidatedOidcAuth, OidcError> {
    // find client
    let client = state
        .client_cache
        .get(&q.client_id)
        .ok_or(OidcError::UnauthorizedClient)?
        .value()
        .clone();

    // redirect_uri must be provided and must match allowlist
    let redirect_uri = validate_redirect_uri(&client, &q.redirect_uri)?;

    // response_type must be "code"
    if q.response_type.clone().unwrap_or_default() != "code" {
        return Err(OidcError::InvalidRequest); //todo wrong response_type
    }

    let scopes = parse_scopes(&client, &q.scope)?;

    // prompt parsing
    let prompt = Prompt::parse(q.prompt.clone()).map_err(|_| OidcError::InvalidRequest)?; //todo add "prompt"
    let pkce = validate_pkce(&client, &q)?;

    if q.state.clone().unwrap_or_default().is_empty() {
        return Err(OidcError::InvalidRequest);
    } //todo add "state"

    // nonce recommended for OIDC
    if q.nonce.clone().unwrap_or_default().is_empty() {
        return Err(OidcError::InvalidRequest);
    } //todo "nonce"

    Ok(ValidatedOidcAuth {
        realm_id,
        client: client.clone(),
        redirect_uri,
        scopes,
        state: q.state.clone(),
        nonce: q.nonce.clone(),
        pkce,
        prompt,
    })
}
