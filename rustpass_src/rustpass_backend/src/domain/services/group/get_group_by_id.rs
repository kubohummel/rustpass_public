use crate::app_state::AppState;
use crate::domain::errors::group_error::GroupError;
use crate::domain::models::group::Group;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_group_by_id(
    state: Arc<AppState>,
    group_id: Uuid,
) -> Result<Option<Group>, GroupError> {
    let db_conn = state.pool.get().await?;

    let group = repositories::group::get_group(group_id, &db_conn).await?;

    Ok(group)
}
