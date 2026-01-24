use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::client::Client;
use crate::domain::models::oidc::auth_query::OidcAuthQuery;
use crate::domain::models::oidc::pkce::Pkce;
use crate::domain::services::auth::oidc::pkce::validate_pkce_challenge::validate_pkce_challenge;

pub fn validate_pkce(client: &Client, q: &OidcAuthQuery) -> Result<Option<Pkce>, OidcError> {
    let pkce_required = client.require_pkce;

    match (&q.code_challenge, &q.code_challenge_method) {
        (Some(challenge), Some(method)) => {
            if method != "S256" {
                return Err(OidcError::InvalidRequest(
                    "code_challenge_method".to_string(),
                ));
            }
            validate_pkce_challenge(challenge)?;
            Ok(Some(Pkce {
                code_challenge: challenge.clone(),
                method: method.clone(),
            }))
        }
        (None, None) if !pkce_required => Ok(None),
        _ => Err(OidcError::InvalidRequest("pkce".to_string())),
    }
}
