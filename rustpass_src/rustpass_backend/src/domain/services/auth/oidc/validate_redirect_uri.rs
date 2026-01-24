use crate::domain::errors::oidc_error::OidcError;
use crate::domain::models::client::Client;

pub fn validate_redirect_uri(
    client: &Client,
    redirect_uri: &Option<String>,
) -> Result<String, OidcError> {
    let redirect_uri = redirect_uri.clone().unwrap_or_default();
    if client.redirect_uris.contains(&redirect_uri) {
        return Ok(redirect_uri);
    }
    Err(OidcError::InvalidRequest("redirect_uri".to_string()))
}
