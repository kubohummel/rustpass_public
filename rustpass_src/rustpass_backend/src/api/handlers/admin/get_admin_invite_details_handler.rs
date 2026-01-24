use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::admin_invite_details_response::AdminInviteDetailsResponse;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/admin/invite/{token}",
    params(
        ("token" = Uuid, Path, description = "Admin invitation token", example = "")
    ),
    responses(
        (status = 200, description = "Admin invitation details retrieved", body = AdminInviteDetailsResponse),
        (status = 404, description = "Invitation not found or expired"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "admin"
)]
#[debug_handler]
pub async fn get_admin_invite_details_handler(
    Path(token): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<AdminInviteDetailsResponse>, ApiError> {
    let redis_invite =
        crate::infrastructure::redis::admin_invites::get_admin_invite_details::get_admin_invite_details(state, token)
            .await?;
    Ok(Json(AdminInviteDetailsResponse::from(redis_invite)))
}
