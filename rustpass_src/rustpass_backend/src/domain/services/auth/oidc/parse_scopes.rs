use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::client::Client;

pub fn parse_scopes(
    client: &Client,
    scopes_str: &Option<String>,
) -> Result<Vec<String>, OidcError> {
    let scopes: Vec<String> = scopes_str
        .clone()
        .unwrap_or_default()
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    if !scopes.iter().any(|s| s == "openid") {
        return Err(OidcError::InvalidRequest("scope".to_string()));
    }

    //check if requested scopes are subset of allowed scopes
    for s in &scopes {
        if !client.allowed_scopes.iter().any(|allowed| allowed == s) {
            return Err(OidcError::InvalidRequest("scope".to_string()));
        }
    }

    Ok(scopes)
}
