use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn delete_client(state: Arc<AppState>, client_id: Uuid) -> Result<(), ClientError> {
    let db_conn = state.pool.get().await?;

    let existing_client = repositories::client::get_client(client_id, &db_conn).await?;
    if existing_client.is_none() {
        return Err(ClientError::ClientNotFound(client_id));
    }

    repositories::client::delete_client(client_id, &db_conn).await?;

    state.client_cache.remove(&client_id);

    Ok(())
}
