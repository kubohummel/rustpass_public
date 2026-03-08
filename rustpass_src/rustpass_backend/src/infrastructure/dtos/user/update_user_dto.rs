use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct UpdateUserDto {
    #[schema(example = "John")]
    #[validate(length(min = 1, message = "First name cannot be empty"))]
    pub first_name: String,

    #[schema(example = "Doe")]
    #[validate(length(min = 1, message = "Last name cannot be empty"))]
    pub last_name: String,
}
