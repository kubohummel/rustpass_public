use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisMfaSession {
    pub user_id: Uuid,
    pub code: String,
    pub email: String,
    pub realm_id: Uuid,
    pub role_id: UserRole,
}
