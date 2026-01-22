use crate::domain::models::permission::permission::CreatePermission;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CreatePermissionDto {
    pub realm_id: Uuid,

    pub created_by: Uuid,

    pub client_id: Uuid,

    pub name: String,

    pub description: String,
}

impl From<CreatePermission> for CreatePermissionDto {
    fn from(data: CreatePermission) -> Self {
        Self {
            realm_id: data.realm_id,
            created_by: data.created_by,
            client_id: data.client_id,
            name: data.name,
            description: data.description,
        }
    }
}
