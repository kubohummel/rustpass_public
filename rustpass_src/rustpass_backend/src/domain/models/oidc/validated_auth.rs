use crate::domain::models::client::Client;
use crate::domain::models::oidc::pkce::Pkce;
use crate::domain::models::oidc::prompt::Prompt;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValidatedOidcAuth {
    pub realm_id: Uuid,
    pub client: Client,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
    pub state: Option<String>,
    pub nonce: Option<String>,
    pub pkce: Option<Pkce>,
    pub prompt: Prompt,
}
