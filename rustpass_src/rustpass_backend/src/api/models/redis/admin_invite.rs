use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RedisAdminInvite {
    pub email: String,
    pub realm_id: Option<Uuid>, // None for SystemAdmin, Some(uuid) for Admin
    pub role: UserRole,
    pub token: Uuid,
    pub invited_by: Uuid,
    pub first_name: String,
    pub last_name: String,
}
