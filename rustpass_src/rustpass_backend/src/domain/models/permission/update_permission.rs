use crate::api::models::permission::update_permission_request::UpdatePermissionRequest;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct UpdatePermission {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

impl UpdatePermission {
    pub fn from(data: UpdatePermissionRequest, id: Uuid) -> Self {
        Self {
            id,
            name: data.name,
            description: data.description,
        }
    }
}
