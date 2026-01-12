use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct CreateUserDto {
    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = 2, nullable = true)]
    pub created_by: Option<i64>,

    #[schema(example = 2)]
    #[validate(range(min = 1, max = 3, message = "role does not exist"))]
    pub role_id: i64,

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
