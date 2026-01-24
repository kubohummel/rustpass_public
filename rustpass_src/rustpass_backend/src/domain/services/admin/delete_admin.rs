use std::sync::Arc;

use uuid::Uuid;

use crate::app_state::AppState;

pub async fn delete_admin(
    state: Arc<AppState>,
    admin_id: Uuid,
) -> Result<(), crate::domain::errors::admin_error::AdminError> {
    let db_conn = state.pool.get().await?;
    let existing_admin =
        crate::infrastructure::repositories::admin::get_admin_by_id(admin_id, &db_conn).await?;
    if existing_admin.is_none() {
        return Err(crate::domain::errors::admin_error::AdminError::AdminNotFound(admin_id));
    }

    // Actually delete the admin, obviously
    crate::infrastructure::repositories::admin::delete_admin(admin_id, &db_conn).await?;

    Ok(())
}
