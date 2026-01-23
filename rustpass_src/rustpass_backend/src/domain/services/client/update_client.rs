use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;
use crate::domain::models::client::Client;
use crate::infrastructure::dtos::client::UpdateClientDto;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn update_client(
    state: Arc<AppState>,
    client_id: Uuid,
    data: UpdateClientDto,
) -> Result<Client, ClientError> {
    let db_conn = state.pool.get().await?;

    let existing_client = repositories::client::get_client(client_id, &db_conn).await?;
    if existing_client.is_none() {
        return Err(ClientError::ClientNotFound(client_id));
    }

    let client = repositories::client::update_client(client_id, data, &db_conn).await?;

    state.client_cache.insert(client_id, client.clone());

    Ok(client)
}
