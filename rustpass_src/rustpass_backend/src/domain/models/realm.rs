use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Realm {
    pub id: i64,
    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: Option<String>,
}
