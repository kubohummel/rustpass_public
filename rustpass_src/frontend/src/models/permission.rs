use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Permission {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub created_by: Uuid,
    pub name: String,
    pub description: String,
}
