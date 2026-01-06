use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Permission {
    pub id: i64,
    pub realm_id: i64,
    pub created_by: i64,
    pub created_at: i64,
    pub name: String,
    pub description: String,
}
