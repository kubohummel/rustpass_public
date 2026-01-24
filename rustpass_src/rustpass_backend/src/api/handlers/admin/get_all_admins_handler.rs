use crate::api::errors::api_error::ApiError;
use crate::api::models::admin::Admin;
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
        (status = 200, body = Vec<Admin>,
            description = "Returns all admins including system admins (realm_id = null)"),
    ),
    tag = "admin"
)]
#[debug_handler]
pub async fn get_all_admins_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<Uuid>,
) -> Result<Json<Vec<Admin>>, ApiError> {
    let admins = services::admin::get_all_admins::get_all_admins(state).await?;

    Ok(Json(admins))
}
