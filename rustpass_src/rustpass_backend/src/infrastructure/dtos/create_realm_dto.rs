use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct CreateRealmDto {
    #[schema(example = "My Realm")]
    pub name: String,

    #[schema(example = "This is my realm description.", nullable = true)]
    pub description: Option<String>,
}