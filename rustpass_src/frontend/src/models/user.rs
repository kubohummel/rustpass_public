use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct InviteUserDto {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub role: i32,
    pub user_id: Uuid,
    pub realm_id: Uuid,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct User {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub role_id: i64,
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Serialize)]
pub struct UpdateCredentialsRequest {
    pub realm_id: Uuid,
    pub role_id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub created_by: Option<Uuid>,
}

#[derive(PartialEq, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    SystemAdmin,
    Admin,
    User,
    Unknown(i64),
}

impl From<i64> for UserRole {
    fn from(id: i64) -> Self {
        match id {
            1 => Self::SystemAdmin,
            2 => Self::Admin,
            3 => Self::User,
            other => Self::Unknown(other),
        }
    }
}

impl UserRole {
    pub fn to_config(&self) -> (&'static str, &'static str) {
        match self {
            Self::SystemAdmin => (
                "SYSTEM ADMIN",
                "text-purple-400 border-purple-900/50 bg-purple-950/30",
            ),
            Self::Admin => ("ADMIN", "text-blue-400 border-blue-900/50 bg-blue-950/30"),
            Self::User => ("USER", "text-gray-400 border-gray-800 bg-gray-900/30"),
            Self::Unknown(_) => (
                "UNKNOWN",
                "text-yellow-600 border-yellow-900/20 bg-yellow-950/10",
            ),
        }
    }
}
