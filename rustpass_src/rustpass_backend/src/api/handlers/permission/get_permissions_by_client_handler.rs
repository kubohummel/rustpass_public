use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::permission::Permission;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/permission/client/{client_id}",
    params(
        ("client_id" = Uuid, Path, description = "UUID of the client")
    ),
    responses(
        (status = 200, description = "List of permissions for the specified client", body = [Permission]),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "permission"
)]
pub async fn get_permissions_by_client_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<Permission>>, ApiError> {
    let permissions = services::permission::get_permissions_by_client::get_permissions_by_client(
        state, client_id,
    )
    .await?;

    Ok(Json::from(permissions))
}
