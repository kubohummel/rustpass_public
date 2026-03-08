use std::sync::Arc;

use uuid::Uuid;

use crate::{
    app_state::AppState,
    domain::{errors::admin_error::AdminError, models::admin::Admin},
};

pub async fn get_admin_by_id(
    state: Arc<AppState>,
    admin_id: Uuid,
) -> Result<Option<Admin>, AdminError> {
    let db_conn = state.pool.get().await?;

    let admin =
        crate::infrastructure::repositories::admin::get_admin_by_id(admin_id, &db_conn).await?;
    Ok(admin)
}
