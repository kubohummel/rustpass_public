use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pkce {
    pub code_challenge: String,
    pub method: String, // "S256"
}
