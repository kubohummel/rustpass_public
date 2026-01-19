use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Permission {
    #[schema(example = "")]
    pub id: Uuid,

    #[schema(example = "")]
    pub realm_id: Uuid,

    #[schema(example = "", nullable = true)]
    pub created_by: Option<Uuid>,

    #[schema(example = "File.Write")]
    pub name: String,

    #[schema(example = "Allows writing to files")]
    pub description: String,
}
