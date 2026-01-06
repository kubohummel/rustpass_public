use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateUserDto {
    pub realm_id: i64,
    pub created_by: i64,
    pub role_id: i64,
    pub email: String,
    pub username: String,
    pub password_hash: String,
    pub password_salt: String,
}
