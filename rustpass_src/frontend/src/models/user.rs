use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct InviteUserDto {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub user_id: Uuid,
    pub realm_id: Uuid,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct User {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct UpdateUserDto {
    pub first_name: String,
    pub last_name: String,
}
