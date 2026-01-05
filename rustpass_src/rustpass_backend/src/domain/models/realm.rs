#[derive(Debug, Clone)]
pub struct Realm {
    pub id: i64,
    pub upper_realm_id: Option<i64>,
    pub created_by: Option<i64>,
    pub name: String,
}
