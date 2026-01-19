use crate::app_state::AppState;
use crate::domain::errors::group_error::GroupError;
use crate::infrastructure::repositories::group as group_repository;
use std::sync::Arc;
use uuid::Uuid;

pub async fn delete_group(state: Arc<AppState>, group_id: Uuid) -> Result<(), GroupError> {
    let db_conn = state.pool.get().await?;

    group_repository::delete_group(group_id, &db_conn).await?;

    Ok(())
}
