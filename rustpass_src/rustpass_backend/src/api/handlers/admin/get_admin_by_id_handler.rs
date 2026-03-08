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
    path = "/realm/{realm_id}/admin/{admin_id}",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID"),
        ("admin_id" = Uuid, Path, description = "Admin ID")
    ),
    responses(
        (status = 200, body = AdminResponse),
        (status = 404, description = "admin not found")
    ),
    tag = "admin"
)]
#[debug_handler]
pub async fn get_admin_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, admin_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<AdminResponse>, ApiError> {
    let admin = services::admin::get_admin_by_id::get_admin_by_id(state, admin_id)
        .await?
        .ok_or_else(|| {
            ApiError::AdminError(
                crate::domain::errors::admin_error::AdminError::AdminNotFound(admin_id),
            )
        })?;

    Ok(Json(AdminResponse::from(admin)))
}
