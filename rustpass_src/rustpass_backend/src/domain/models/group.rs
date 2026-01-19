use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Group {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub created_by: Uuid,
    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: String,
}
