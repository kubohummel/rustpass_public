use crate::domain::enums::roles::UserRole;
use crate::domain::models::admin::Admin;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct IdentityResponse {
    #[schema(example = "Admin")]
    pub role: UserRole,

    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub realm_id: Uuid,

    #[schema(example = "John")]
    pub first_name: String,

    #[schema(example = "Doe")]
    pub last_name: String,
}

impl From<Admin> for IdentityResponse {
    fn from(user: Admin) -> Self {
        IdentityResponse {
            role: user.role,
            realm_id: user.realm_id.unwrap_or_default(),
            first_name: user.first_name,
            last_name: user.last_name,
        }
    }
}
