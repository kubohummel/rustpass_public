use crate::app_state::AppState;
use crate::domain::errors::group_error::GroupError;
use crate::domain::models::group::Group;
use crate::infrastructure::dtos::group::update_group_dto::UpdateGroupDto;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn update_group(
    state: Arc<AppState>,
    group: UpdateGroupDto,
) -> Result<Group, GroupError> {
    let db_conn = state.pool.get().await?;

    let group = repositories::group::update_group(&group, &db_conn).await?;

    Ok(group)
}
