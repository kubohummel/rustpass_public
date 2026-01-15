use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SessionValue {
    pub user_id: String,
    pub refresh_hash: String,
    pub created_at: i64,
}
