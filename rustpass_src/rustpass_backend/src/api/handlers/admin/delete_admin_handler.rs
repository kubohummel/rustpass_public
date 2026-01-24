use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use axum_macros::debug_handler;
use uuid::Uuid;

use crate::{api::errors::api_error::ApiError, app_state::AppState};

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}/admin/{admin_id}",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID"),
        ("admin_id" = Uuid, Path, description = "Admin ID")
    ),
    responses(
        (status = 204, description = "Admin deleted successfully"),
        (status = 404, description = "Admin not found")
    ),
    tag = "admin"
)]
#[debug_handler]
pub async fn delete_admin_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, admin_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    crate::domain::services::admin::delete_admin::delete_admin(state, admin_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
