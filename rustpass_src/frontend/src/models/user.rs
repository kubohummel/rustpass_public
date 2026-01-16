use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct InviteUserDto {
    pub email: String,
    pub role: i32,
    pub user_id: i64,
    pub realm_id: i64,
}