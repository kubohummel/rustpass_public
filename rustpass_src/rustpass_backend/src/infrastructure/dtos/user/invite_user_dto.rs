use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, Validate)]
pub struct InviteUserDto {
    #[schema(example = "joe@mama.sk")]
    #[validate(email)]
    pub email: String,

    #[schema(example = "John")]
    #[validate(length(min = 2, max = 100))]
    pub first_name: String,

    #[schema(example = "Doe")]
    #[validate(length(min = 2, max = 100))]
    pub last_name: String,

    #[schema(example = "johndoe")]
    #[validate(length(min = 3, max = 50))]
    pub username: String,

    #[schema(example = 3)]
    #[validate(range(min = 1, max = 3))]
    pub role: i64,

    #[schema(example = 1)]
    pub user_id: i64,

    #[schema(example = 1)]
    pub realm_id: i64,
}
