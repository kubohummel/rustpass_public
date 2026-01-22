use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Permission {
    #[schema(example = "")]
    pub id: Uuid,

    #[schema(example = "")]
    pub realm_id: Uuid,

    #[schema(example = "")]
    pub client_id: Uuid,

    #[schema(example = "")]
    pub created_by: Uuid,

    #[schema(example = "File.Write")]
    pub name: String,

    #[schema(example = "Allows writing to files")]
    pub description: String,
}

pub struct CreatePermission {
    pub realm_id: Uuid,
    pub client_id: Uuid,
    pub created_by: Uuid,
    pub name: String,
    pub description: String,
}
