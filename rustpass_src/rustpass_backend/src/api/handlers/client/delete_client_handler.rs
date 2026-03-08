use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use serde_json::{Value, json};
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}/client/{client_id}",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID"),
        ("client_id" = Uuid, Path, description = "Client ID")
    ),
    responses(
        (status = 200, body = String),
        (status = 404, description = "client not found")
    ),
    tag = "client"
)]
#[debug_handler]
pub async fn delete_client_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, ApiError> {
    services::client::delete_client::delete_client(state, client_id).await?;

    Ok(Json(json!({"message": "Client deleted successfully"})))
}
