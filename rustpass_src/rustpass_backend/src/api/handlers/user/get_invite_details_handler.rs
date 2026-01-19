use crate::api::errors::api_error::ApiError;
use crate::api::models::redis::invite::RedisInvite;
use crate::app_state::AppState;
use crate::domain::services::redis::redis_keys;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use redis::AsyncTypedCommands;
use std::sync::Arc;
use uuid::Uuid;

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct InviteDetailsResponse {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
}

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
pub async fn get_invite_details_handler(
    Path(token): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<InviteDetailsResponse>, ApiError> {
    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let invite_data: Option<String> = redis.get(redis_keys::invite_key(&token)).await?;

    let invite_data = invite_data.ok_or(ApiError::InviteNotFound)?;

    let redis_invite: RedisInvite = serde_json::from_str(&invite_data)?;

    Ok(Json(InviteDetailsResponse {
        email: redis_invite.email,
        first_name: redis_invite.first_name,
        last_name: redis_invite.last_name,
        username: redis_invite.username,
    }))
}
