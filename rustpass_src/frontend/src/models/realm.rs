use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize, Clone, PartialEq)]
pub struct Realm {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct RealmPayload {
    pub name: String,
    pub description: String,
}
