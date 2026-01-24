use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct TokenRequest {
    pub grant_type: String,
    pub code: String,
    pub redirect_uri: String,
    pub client_id: Uuid,

    pub code_verifier: Option<String>,
    pub client_secret: Option<String>,
}
