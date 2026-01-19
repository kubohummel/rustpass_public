use serde::{Deserialize, Serialize};

use crate::domain::enums::roles::UserRole;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisMfaSession {
    pub user_id: i64,
    pub code: String,
    pub email: String,
    pub realm_id: i64,
    pub role_id: UserRole,
}
