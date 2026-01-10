#[derive(Debug, Clone)]
pub struct Group {
    pub id: i64,
    pub realm_id: i64,
    pub created_by: i64,
    pub created_at: chrono::NaiveDateTime,
    pub name: String,
    pub description: String,
}
