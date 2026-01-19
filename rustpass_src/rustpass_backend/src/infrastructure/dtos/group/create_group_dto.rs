use crate::api::models::group::create_group_request::CreateGroupRequest;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CreateGroupDto {
    pub realm_id: Uuid,
    pub created_by: Uuid,
    pub name: String,
    pub description: String,
}

impl CreateGroupDto {
    pub fn from(data: CreateGroupRequest) -> CreateGroupDto {
        CreateGroupDto {
            realm_id: data.realm_id,
            created_by: data.created_by,
            name: data.name,
            description: data.description,
        }
    }
}
