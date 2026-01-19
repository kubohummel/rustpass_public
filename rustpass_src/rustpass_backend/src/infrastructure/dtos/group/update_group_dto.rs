use uuid::Uuid;
use crate::api::models::group::update_group_request::UpdateGroupRequest;

#[derive(Debug, Clone)]
pub struct UpdateGroupDto {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub name: String,
    pub description: String,
}

impl UpdateGroupDto {
    pub fn from(group: UpdateGroupRequest, id: Uuid) -> Self {
        UpdateGroupDto {
            id,
            realm_id: group.realm_id,
            name: group.name,
            description: group.description,
        }
    }
}
