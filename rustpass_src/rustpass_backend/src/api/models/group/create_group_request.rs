use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct CreateGroupRequest {
    #[schema(example = "")]
    pub realm_id: Uuid,

    #[schema(example = "")]
    pub created_by: Uuid,

    #[schema(example = "Agent")]
    #[validate(length(
        min = 3,
        max = 255,
        message = "name of the group must be between 3 and 255 characters"
    ))]
    pub name: String,

    #[schema(example = "Regular user group with standard permissions")]
    pub description: String,
}
