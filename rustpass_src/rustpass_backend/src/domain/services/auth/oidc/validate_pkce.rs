use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::client::Client;
use crate::domain::models::sso::auth_query::OidcAuthQuery;
use crate::domain::models::sso::pkce::Pkce;

pub fn validate_pkce(client: &Client, q: &OidcAuthQuery) -> Result<Option<Pkce>, OidcError> {
    let pkce_required = client.require_pkce;

    match (&q.code_challenge, &q.code_challenge_method) {
        (Some(challenge), Some(method)) => {
            if method != "S256" {
                return Err(OidcError::InvalidRequest); //todo "code_challenge_method"
            }
            validate_pkce_challenge(challenge)?;
            Ok(Some(Pkce {
                code_challenge: challenge.clone(),
                method: method.clone(),
            }))
        }
        (None, None) if !pkce_required => Ok(None),
        _ => {
            Err(OidcError::InvalidRequest) //todo "pkce"
        }
    }
}

pub fn validate_pkce_challenge(challenge: &str) -> Result<(), OidcError> {
    let len = challenge.len();

    // RFC 7636 allows 43..128 characters for the code verifier/challenge strings.
    // For S256 challenges specifically, 43 chars is the practical minimum.
    if len < 43 || len > 128 {
        return Err(OidcError::InvalidRequest); // or InvalidPkce if you have it
    }

    // Must be base64url charset only: ALPHA / DIGIT / "-" / "_" (no "=" padding)
    if !challenge
        .bytes()
        .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
    {
        return Err(OidcError::InvalidRequest);
    }

    Ok(())
}
