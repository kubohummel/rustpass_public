use crate::api::errors::api_error::ApiError;
use crate::api::models::admin::invite_admin_request::InviteAdminRequest;
use crate::app_state::AppState;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/admin/invite",
    request_body = InviteAdminRequest,
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm to invite admin to")
    ),
    responses(
        (status = 200, description = "Admin invited successfully"),
        (status = 400, description = "Bad Request", body = ApiError),
        (status = 409, description = "Admin already exists", body = ApiError),
        (status = 500, description = "Internal Server Error", body = ApiError),
    ),
    tag = "admin",
    security(
        ("bearer_auth" = [])
    )
)]
#[debug_handler]
pub async fn invite_admin_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<Uuid>,
    Json(data): Json<InviteAdminRequest>,
) -> Result<(), ApiError> {
    services::admin::invite_admin::invite_admin(state, data).await?;
    Ok(())
}
