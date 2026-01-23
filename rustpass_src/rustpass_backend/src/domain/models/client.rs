use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: Option<String>,
}
