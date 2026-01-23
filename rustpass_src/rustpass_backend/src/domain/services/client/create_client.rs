use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;
use crate::domain::models::client::Client;
use crate::infrastructure::dtos::client::CreateClientDto;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn create_client(
    state: Arc<AppState>,
    data: CreateClientDto,
) -> Result<Client, ClientError> {
    let db_conn = state.pool.get().await?;

    // Verify realm exists
    let realm = repositories::realm::get_realm(data.realm_id, &db_conn).await?;
    if realm.is_none() {
        return Err(ClientError::RealmNotFound(data.realm_id));
    }

    let client = repositories::client::create_client(data, &db_conn).await?;

    // Add to cache
    state.client_cache.insert(client.id, client.clone());

    Ok(client)
}
