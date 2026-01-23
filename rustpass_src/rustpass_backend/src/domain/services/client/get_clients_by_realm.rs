use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;
use crate::domain::models::client::Client;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_clients_by_realm(
    state: Arc<AppState>,
    realm_id: Uuid,
) -> Result<Vec<Client>, ClientError> {
    let db_conn = state.pool.get().await?;

    // Verify realm exists
    let realm = repositories::realm::get_realm(realm_id, &db_conn).await?;
    if realm.is_none() {
        return Err(ClientError::RealmNotFound(realm_id));
    }

    let clients = repositories::client::get_clients_by_realm(realm_id, &db_conn).await?;

    Ok(clients)
}
