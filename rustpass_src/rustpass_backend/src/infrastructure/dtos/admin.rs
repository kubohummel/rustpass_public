use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::enums::roles::UserRole;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAdminDto {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
}
