use crate::api::models::permission::create_permission_request::CreatePermissionRequest;
use crate::domain::models::permission::permission::CreatePermission;
use lettre::transport::smtp::client;
use uuid::Uuid;

impl CreatePermission {
    pub fn from(
        data: CreatePermissionRequest,
        created_by: Uuid,
        realm_id: Uuid,
        client_id: Uuid,
    ) -> Self {
        Self {
            realm_id,
            client_id,
            created_by,
            name: data.name,
            description: data.description,
        }
    }
}
