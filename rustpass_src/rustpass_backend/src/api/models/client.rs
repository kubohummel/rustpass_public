use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema, Clone, Deserialize)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,
    #[schema(
        value_type = String,
        format = "date-time",
        example = "2024-01-01T12:30:00"
    )]
    pub created_at: NaiveDateTime,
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
