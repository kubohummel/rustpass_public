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
    path = "/realm/{realm_id}/client/{client_id}",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID"),
        ("client_id" = Uuid, Path, description = "Client ID")
    ),
    responses(
        (status = 200, body = Client),
        (status = 404, description = "client not found")
    ),
    tag = "client"
)]
#[debug_handler]
pub async fn get_client_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Client>, ApiError> {
    let client = services::client::get_client_by_id::get_client_by_id(state, client_id).await?;

    Ok(Json(Client::from(client)))
}
