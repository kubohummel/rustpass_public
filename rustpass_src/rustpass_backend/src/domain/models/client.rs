use uuid::Uuid;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub enabled: bool,

    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: Option<String>,

    pub redirect_uris: Vec<String>,     // allowlist
    pub require_pkce: bool,
}