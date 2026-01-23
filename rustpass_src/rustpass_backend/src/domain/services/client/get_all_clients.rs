use crate::app_state::AppState;
use crate::domain::errors::client_error::ClientError;
use crate::domain::models::client::Client;
use crate::infrastructure::repositories;
use std::sync::Arc;

pub async fn get_all_clients(state: Arc<AppState>) -> Result<Vec<Client>, ClientError> {
    let db_conn = state.pool.get().await?;

    let clients = repositories::client::get_all_clients(&db_conn).await?;

    Ok(clients)
}
