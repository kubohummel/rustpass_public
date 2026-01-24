use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::invite_details_response::InviteDetailsResponse;
use crate::app_state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/user/invite/{token}",
    params(
        ("token" = Uuid, Path, description = "Invitation token", example = "")
    ),
    responses(
        (status = 200, description = "Invitation details retrieved", body = InviteDetailsResponse),
        (status = 404, description = "Invitation not found or expired"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "user"
)]
#[debug_handler]
pub async fn get_user_invite_details_handler(
    Path(token): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<InviteDetailsResponse>, ApiError> {
    let redis_invite =
        crate::infrastructure::redis::user_invites::get_invite_details::get_invite_details(
            state, token,
        )
        .await?;
    Ok(Json(InviteDetailsResponse::from(redis_invite)))
}
