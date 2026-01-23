use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;
use crate::domain::models::client::Client;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_client_by_id(
    state: Arc<AppState>,
    client_id: Uuid,
) -> Result<Client, ClientError> {
    let db_conn = state.pool.get().await?;

    let client = repositories::client::get_client(client_id, &db_conn)
        .await?
        .ok_or(ClientError::ClientNotFound(client_id))?;

    Ok(client)
}
