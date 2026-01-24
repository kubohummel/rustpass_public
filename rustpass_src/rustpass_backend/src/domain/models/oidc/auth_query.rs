use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, Clone)]
pub struct OidcAuthQuery {
    pub client_id: Uuid,
    pub redirect_uri: Option<String>,
    pub response_type: Option<String>,
    pub scope: Option<String>,
    pub state: Option<String>,
    pub nonce: Option<String>,

    // PKCE
    pub code_challenge: Option<String>,
    pub code_challenge_method: Option<String>, // "S256"

    // optional
    pub prompt: Option<String>, // "none", "login"
}
