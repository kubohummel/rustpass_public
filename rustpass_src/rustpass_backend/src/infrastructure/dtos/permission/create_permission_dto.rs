use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct CreatePermissionDto {
    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = 2)]
    pub created_by: i64,

    #[schema(example = "File.Write")]
    #[validate(length(
        min = 3,
        max = 255,
        message = "name of the permission must be between 3 and 255 characters"
    ))]
    pub name: String,

    #[schema(example = "Allows writing to files")]
    pub description: String,
}
