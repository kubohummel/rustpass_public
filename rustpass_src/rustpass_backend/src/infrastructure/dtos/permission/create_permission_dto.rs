use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct CreatePermissionDto {
    #[schema(example = "")]
    pub realm_id: Uuid,

    #[schema(example = "")]
    pub created_by: Uuid,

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
