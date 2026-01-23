use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,

    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: Option<String>,

    pub redirect_uris: Vec<String>, // allowlist
    pub require_pkce: bool,
    pub origin_uris: Vec<String>,
    pub allowed_scopes: Vec<String>,
}
