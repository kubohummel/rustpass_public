use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::models::permission::permission_with_assignment::PermissionWithAssignment;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_user_available_permissions(
    state: Arc<AppState>,
    realm_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<PermissionWithAssignment>, UserError> {
    let db_conn = state.pool.get().await?;
    let permissions =
        repositories::permission::get_permissions_with_client_details(realm_id, user_id, &db_conn)
            .await?;

    Ok(permissions)
}
