use crate::api::errors::api_error::ApiError;
use crate::api::models::client::Client;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/client",
    responses(
        (status = 200, body = Vec<Client>),
        (status = 404, description = "clients not found")
    ),
    tag = "client"
)]
#[debug_handler]
pub async fn get_all_clients_handler(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Client>>, ApiError> {
    let clients = services::client::get_all_clients::get_all_clients(state).await?;

    Ok(Json(clients.into_iter().map(Client::from).collect()))
}
