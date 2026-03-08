use crate::api::errors::api_error::ApiError;
use crate::api::models::admin::admin_response::AdminResponse;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/admin",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID")
    ),
    responses(
        (status = 200, body = Vec<AdminResponse>,
            description = "Returns only admins for the specified realm"),
    ),
    tag = "admin"
)]
#[debug_handler]
pub async fn get_admins_by_realm_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<Uuid>,
) -> Result<Json<Vec<AdminResponse>>, ApiError> {
    let admins = services::admin::get_admins_by_realm::get_admins_by_realm(state, realm_id).await?;

    Ok(Json(admins))
}
