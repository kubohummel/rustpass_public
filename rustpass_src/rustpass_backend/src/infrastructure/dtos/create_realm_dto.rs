use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct CreateRealmDto {
    #[schema(example = "My Realm")]
    #[validate(length(
        min = 1,
        max = 255,
        message = "Name must be between 1 and 255 characters"
    ))]
    pub name: String,

    #[schema(example = "This is my realm description.", nullable = true)]
    pub description: Option<String>,
}
