use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RedisInvite {
    pub email: String,
    pub realm_id: Uuid,
    pub token: String,
    pub invited_by: Uuid,
    pub role: UserRole,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
}
