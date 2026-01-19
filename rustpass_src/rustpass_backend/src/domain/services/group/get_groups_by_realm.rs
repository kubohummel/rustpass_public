use crate::app_state::AppState;
use crate::domain::errors::group_error::GroupError;
use crate::domain::models::group::Group;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_groups_by_realm(
    state: Arc<AppState>,
    realm_id: Uuid,
) -> Result<Vec<Group>, GroupError> {
    let client = state.pool.get().await?;

    let groups = repositories::group::get_groups_by_realm(realm_id, &client).await?;
    Ok(groups)
}
