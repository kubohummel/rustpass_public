use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct Realm {
    pub id: Uuid,
    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: Option<String>,
}
