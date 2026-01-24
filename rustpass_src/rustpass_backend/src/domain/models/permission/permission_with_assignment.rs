use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PermissionWithAssignment {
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

    #[schema(example = "My Client")]
    pub client_name: String,

    #[schema(example = "Client description")]
    pub client_description: Option<String>,

    /// User ID if this permission is assigned to the specified user, None otherwise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned_user_id: Option<Uuid>,
}
