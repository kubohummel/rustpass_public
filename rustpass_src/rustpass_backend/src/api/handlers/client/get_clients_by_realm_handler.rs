use crate::api::errors::api_error::ApiError;
use crate::api::models::client::Client;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/client/realm/{realm_id}",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID")
    ),
    responses(
        (status = 200, body = Vec<Client>),
        (status = 404, description = "clients not found")
    ),
    tag = "client"
)]
#[debug_handler]
pub async fn get_clients_by_realm_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Vec<Client>>, ApiError> {
    let clients =
        services::client::get_clients_by_realm::get_clients_by_realm(state, realm_id).await?;

    Ok(Json(clients.into_iter().map(Client::from).collect()))
}
