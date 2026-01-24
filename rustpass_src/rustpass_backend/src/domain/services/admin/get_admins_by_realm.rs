use crate::api::models::admin::Admin;
use crate::app_state::AppState;
use crate::domain::errors::admin_error::AdminError;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_admins_by_realm(
    state: Arc<AppState>,
    realm_id: Uuid,
) -> Result<Vec<Admin>, AdminError> {
    let db_conn = state.pool.get().await?;

    let admins = repositories::admin::get_admins_by_realm(realm_id, &db_conn).await?;

    Ok(admins.into_iter().map(Admin::from).collect())
}
