use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct PermissionWithAssignment {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub created_by: Uuid,
    pub name: String,
    pub description: String,
    pub client_name: String,
    pub client_description: Option<String>,
    pub assigned_user_id: Option<Uuid>,
}
