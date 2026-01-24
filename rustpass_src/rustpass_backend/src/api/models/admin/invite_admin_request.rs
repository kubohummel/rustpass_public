use crate::domain::enums::roles::UserRole;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct InviteAdminRequest {
    #[schema(example = "admin@example.com")]
    #[validate(email)]
    pub email: String,

    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub invited_by: Uuid,

    #[schema(example = "null")]
    pub realm_id: Option<Uuid>,

    #[schema(example = "admin")]
    pub role: UserRole,

    #[schema(example = "Jane")]
    pub first_name: String,

    #[schema(example = "Smith")]
    pub last_name: String,
}
