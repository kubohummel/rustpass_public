use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct UpdateGroupRequest {
    #[schema(example = "1")]
    pub realm_id: i64,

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
