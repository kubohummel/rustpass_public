use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisMfaCode {
    pub user_id: i64,
    pub code: String,
    pub email: String,
}
