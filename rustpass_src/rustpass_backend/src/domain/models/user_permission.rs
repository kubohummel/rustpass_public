use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserPermission {
    #[schema(example = "")]
    pub user_id: Uuid,

    #[schema(example = "")]
    pub permission_id: Uuid,

    #[schema(example = "")]
    pub created_by: Uuid,
}
