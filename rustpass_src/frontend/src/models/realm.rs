use serde::{Deserialize, Serialize};
#[derive(Deserialize, Serialize, Clone, PartialEq)]
pub struct Realm {
    pub id: i64,
    pub name: String,
    pub description: String,
}
