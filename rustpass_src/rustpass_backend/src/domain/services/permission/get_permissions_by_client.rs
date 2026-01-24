use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::permission::Permission;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_permissions_by_client(
    state: Arc<AppState>,
    client_id: Uuid,
) -> Result<Vec<Permission>, ApiError> {
    let db_conn = state.pool.get().await?;

    let permissions = crate::infrastructure::repositories::permission::get_permissions_by_client(
        client_id, &db_conn,
    )
    .await?;

    Ok(permissions)
}
