#[derive(Debug, Clone)]
pub struct Permission {
    pub id: i64,
    pub realm_id: i64,
    pub created_by: Option<i64>,
    pub name: String,
}
