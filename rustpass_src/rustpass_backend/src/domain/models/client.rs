use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,

    pub created_at: NaiveDateTime,
    pub name: String,
    pub description: Option<String>,

    pub redirect_uris: Vec<String>, // allowlist
    pub require_pkce: bool,
    pub origin_uris: Vec<String>, // allowlist
    pub allowed_scopes: Vec<String>,

}

impl From<crate::api::models::client::Client> for Client {
    fn from(client: crate::api::models::client::Client) -> Self {
        Self {
            id: client.id,
            realm_id: client.realm_id,
            created_at: client.created_at,
            name: client.name,
            description: client.description,
            redirect_uris: vec![],
            require_pkce: false,
            origin_uris: vec![],
            allowed_scopes: vec![]
        }
    }
}

impl Client {
    pub fn update_from_api_model(&mut self, api_model: &crate::api::models::client::Client) {
        self.name = api_model.name.clone();
        self.description = api_model.description.clone();
    }
}
