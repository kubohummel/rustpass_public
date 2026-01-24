use crate::api::errors::api_error::ApiError;
use crate::api::models::client::Client;
use crate::app_state::AppState;
use crate::domain::services;
use crate::infrastructure::dtos::client::CreateClientDto;
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/client/create",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID")
    ),
    request_body = CreateClientDto,
    responses(
        (status = 200, body = Client),
        (status = 404, description = "client creation failed")
    ),
    tag = "client"
)]
#[debug_handler]
pub async fn create_client_handler(
    State(state): State<Arc<AppState>>,
    Json(dto): Json<CreateClientDto>,
) -> Result<Json<Client>, ApiError> {
    let client = services::client::create_client::create_client(state, dto).await?;

    Ok(Json(Client::from(client)))
}
