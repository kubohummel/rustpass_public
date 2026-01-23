use crate::domain::models::client::Client;
use crate::domain::models::sso::pkce::Pkce;
use crate::domain::models::sso::prompt::Prompt;

#[derive(Debug)]
pub struct ValidatedOidcAuth {
    pub realm: String,
    pub client: Client,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
    pub state: Option<String>,
    pub nonce: Option<String>,
    pub pkce: Option<Pkce>,
    pub prompt: Prompt,
}
