use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct CreatePermissionRequest {
    #[schema(example = "")]
    pub client_id: Uuid,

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
