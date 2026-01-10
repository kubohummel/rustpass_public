use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreatePermissionDto {
    pub realm_id: i64,
    pub created_by: i64,
    pub name: String,
    pub description: String,
}
