use crate::api::models::client::Client;
use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;

use crate::infrastructure::dtos::client::CreateClientDto;
use crate::infrastructure::repositories;
use crate::infrastructure::repositories::client::get_client_with_redirect_and_origin_uris;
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

    match get_client_with_redirect_and_origin_uris(client.id, &db_conn).await? {
        Some(c) => {
            state.client_cache.insert(client.id, c);
        }
        None => {}
    };

    Ok(client)
}
