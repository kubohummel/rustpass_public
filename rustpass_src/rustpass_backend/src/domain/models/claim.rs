use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    // registered
    pub iss: String,
    pub sub: String, // user_id
    pub aud: String,
    pub exp: u64,
    pub iat: u64,
    pub jti: String,

    // custom
    pub sid: String,              // session id
    pub permissions: Vec<String>, // or roles/scope
}
