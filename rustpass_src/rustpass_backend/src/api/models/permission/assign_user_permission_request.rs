use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct AssignUserPermissionRequest {
    #[schema(example = "")]
    pub permission_id: Uuid,
}
