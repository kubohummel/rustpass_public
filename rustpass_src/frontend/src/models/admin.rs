use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Admin {
    pub id: Uuid,
    pub realm_id: Option<Uuid>,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: AdminRole,
}

#[derive(Serialize)]
pub struct InviteAdminDto {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub invited_by: Uuid,
    pub realm_id: Option<Uuid>,
    pub role: AdminRole,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct UpdateAdminRequest {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Serialize)]
pub struct UpdateCredentialsRequest {
    pub realm_id: Uuid,
    pub email: String,
    pub role: AdminRole,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(PartialEq, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdminRole {
    SystemAdmin,
    Admin,
}

impl AdminRole {
    pub fn to_config(&self) -> (&'static str, &'static str) {
        match self {
            Self::SystemAdmin => (
                "SYSTEM ADMIN",
                "text-purple-400 border-purple-900/50 bg-purple-950/30",
            ),
            Self::Admin => ("ADMIN", "text-blue-400 border-blue-900/50 bg-blue-950/30"),
        }
    }
}
