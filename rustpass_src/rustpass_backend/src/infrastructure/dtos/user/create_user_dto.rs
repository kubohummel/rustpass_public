use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct CreateUserDto {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub realm_id: Uuid,

    #[schema(example = "550e8400-e29b-41d4-a716-446655440000", nullable = true)]
    pub created_by: Option<Uuid>,

    #[schema(example = "User")]
    pub role: UserRole,

    #[schema(example = "")]
    #[validate(email)]
    pub email: String,

    #[schema(example = "")]
    #[validate(length(
        min = 4,
        max = 50,
        message = "username must be between 3 and 30 characters"
    ))]
    pub username: String,

    #[schema(example = "")]
    pub password_hash: String,

    #[schema(example = "John")]
    pub first_name: String,

    #[schema(example = "Doe")]
    pub last_name: String,
}
