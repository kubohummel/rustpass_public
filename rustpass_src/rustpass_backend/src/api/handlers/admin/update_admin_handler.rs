use crate::api::errors::api_error::ApiError;
use crate::api::models::admin::admin_response::AdminResponse;
use crate::app_state::AppState;
use crate::domain::services;
use crate::infrastructure::dtos::admin::UpdateAdminDto;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "/realm/{realm_id}/admin/{admin_id}",
    params(
        ("realm_id" = Uuid, Path, description = "Realm ID"),
        ("admin_id" = Uuid, Path, description = "Admin ID")
    ),
    request_body = UpdateAdminDto,
    responses(
        (status = 200, body = AdminResponse),
        (status = 404, description = "admin not found")
    ),
    tag = "admin"
)]
#[debug_handler]
pub async fn update_admin_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, admin_id)): Path<(Uuid, Uuid)>,
    Json(dto): Json<UpdateAdminDto>,
) -> Result<Json<AdminResponse>, ApiError> {
    let admin = services::admin::update_admin::update_admin(state, admin_id, dto).await?;

    Ok(Json(admin))
}
