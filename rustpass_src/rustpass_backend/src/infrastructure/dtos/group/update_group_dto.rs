use crate::api::models::group::update_group_request::UpdateGroupRequest;

#[derive(Debug, Clone)]
pub struct UpdateGroupDto {
    pub id: i64,
    pub realm_id: i64,
    pub name: String,
    pub description: String,
}

impl UpdateGroupDto {
    pub fn from(group: UpdateGroupRequest, id: i64) -> Self {
        UpdateGroupDto {
            id,
            realm_id: group.realm_id,
            name: group.name,
            description: group.description,
        }
    }
}
