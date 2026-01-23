use chrono::NaiveDateTime;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub created_at: i64,
    pub name: String,
    pub description: Option<String>,
}

impl From<crate::domain::models::client::Client> for Client {
    fn from(client: crate::domain::models::client::Client) -> Self {
        Self {
            id: client.id,
            realm_id: client.realm_id,
            created_at: client.created_at,
            name: client.name,
            description: client.description,
        }
    }
}
