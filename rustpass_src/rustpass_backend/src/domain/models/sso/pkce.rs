#[derive(Debug, Clone)]
pub struct Pkce {
    pub code_challenge: String,
    pub method: String, // "S256"
}