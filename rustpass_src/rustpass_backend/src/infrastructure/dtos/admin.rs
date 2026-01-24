use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::enums::roles::UserRole;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAdminDto {
    pub realm_id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAdminDto {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
}

pub struct AdminDto {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    pub created_at: chrono::NaiveDateTime,
}
