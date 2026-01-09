use serde::{Serialize, Deserialize};
use utoipa::ToSchema;
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct CreateGroupDto {
    #[schema(example = "1")]
    pub realm_id: i64,

    #[schema(example = "2")]
    pub created_by: i64,

    #[schema(example = "Users")]
    pub name: String,
    
    #[schema(example = "Regular users group with standard permissions")]
    pub description: String,
}