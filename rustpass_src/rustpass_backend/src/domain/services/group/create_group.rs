use crate::api::models::group::create_group_request::CreateGroupRequest;
use crate::app_state::AppState;
use crate::domain::errors::group_error::GroupError;
use crate::domain::models::group::Group;
use crate::infrastructure::dtos::group::create_group_dto::CreateGroupDto;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn create_group(
    state: Arc<AppState>,
    data: CreateGroupRequest,
) -> Result<Group, GroupError> {
    let db_conn = state.pool.get().await?;

    let existing_group =
        repositories::group::get_group_by_name(data.realm_id, &data.name, &db_conn).await?;
    if existing_group.is_some() {
        return Err(GroupError::GroupAlreadyExists(data.name));
    }

    let create_group = CreateGroupDto::from(data);
    let group = repositories::group::create_group(&create_group, &db_conn).await?;

    Ok(group)
}
