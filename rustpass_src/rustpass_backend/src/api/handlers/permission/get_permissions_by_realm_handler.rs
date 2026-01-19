use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::repositories::permission::get_permissions_by_realm;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/permission/realm/{realm_id}",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm to retrieve permissions for", example = "")
    ),
    responses(
        (status = 200, body = [Permission]),
        (status = 404, description = "Permissions not found for the specified realm")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn get_permissions_by_realm_handler(
    Path(realm_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Permission>>, ApiError> {
    let client = state.pool.get().await?;

    let permissions = get_permissions_by_realm(realm_id, &client).await?;

    Ok(Json(permissions))
}
