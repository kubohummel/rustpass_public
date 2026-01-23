use std::sync::Arc;
use axum::extract::State;
use uuid::Uuid;
use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::models::sso::auth_query::OidcAuthQuery;
use crate::domain::models::sso::validated_auth::ValidatedOidcAuth;

async fn validate_authorize_request(
    State(state): State<Arc<AppState>>,
    realm_id: Uuid,
    q: &OidcAuthQuery,
) -> Result<ValidatedOidcAuth, AuthError> { //todo wrong error
    // client_id is required
    if q.client_id.trim().is_empty() {
        return Err(AuthError::JwtError);
    }

    // Find client
    let client = state
        .client_cache

        .await
        .ok_or(AuthError::UnauthorizedClient)?;

    if !client.enabled {
        return Err(AuthError::UnauthorizedClient);
    }

    // redirect_uri must be provided and must match allowlist
    let redirect_uri = q
        .redirect_uri
        .as_deref()
        .ok_or(AuthError::InvalidRequest("redirect_uri"))?;

    validate_redirect_uri(&client, redirect_uri)?;

    // response_type must be "code"
    let response_type = q.response_type.as_deref().unwrap_or("");
    if response_type != "code" {
        return Err(AuthError::UnsupportedResponseType);
    }

    // scope must contain "openid"
    let scopes_raw = q.scope.as_deref().ok_or(AuthError::InvalidRequest("scope"))?;
    let scopes = parse_scopes(scopes_raw);

    if !scopes.iter().any(|s| s == "openid") {
        return Err(AuthError::InvalidScope);
    }

    // requested scopes must be subset of allowed scopes
    for s in &scopes {
        if !client.allowed_scopes.iter().any(|allowed| allowed == s) {
            return Err(AuthError::InvalidScope);
        }
    }

    // prompt parsing
    let prompt = Prompt::parse(q.prompt.as_deref())?;

    // PKCE rules
    let pkce_required = client.is_public || client.require_pkce;

    let pkce = match (&q.code_challenge, &q.code_challenge_method) {
        (Some(challenge), Some(method)) => {
            if method != "S256" {
                return Err(AuthError::InvalidRequest("code_challenge_method"));
            }
            validate_pkce_challenge(challenge)?;
            Some(Pkce {
                code_challenge: challenge.clone(),
                method: method.clone(),
            })
        }
        (None, None) if !pkce_required => None,
        _ => {
            // partially missing or required but absent
            return Err(AuthError::InvalidRequest("pkce"));
        }
    };

    // state is strongly recommended; you can enforce it
    // If you want to enforce:
    // if q.state.as_deref().unwrap_or("").is_empty() { return Err(AuthError::InvalidRequest("state")); }

    // nonce recommended for OIDC
    // Keycloak doesn't always hard-require it, but it’s a good idea.
    // If you want to enforce:
    // if q.nonce.as_deref().unwrap_or("").is_empty() { return Err(AuthError::InvalidRequest("nonce")); }

    Ok(ValidatedAuthRequest {
        realm: realm.to_string(),
        client,
        redirect_uri: redirect_uri.to_string(),
        scopes,
        state: q.state.clone(),
        nonce: q.nonce.clone(),
        pkce,
        prompt,
    })
}
