use crate::api::errors::api_error::ApiError;
use crate::api::models::redis::invite::RedisInvite;
use crate::app_state::AppState;
use crate::domain::services::mail::send_invite_mail;
use crate::domain::services::redis::redis_keys;
use crate::infrastructure::dtos::user::invite_user_dto::InviteUserDto;
use crate::infrastructure::repositories::user::get_user_by_email;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use redis::AsyncTypedCommands;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/user/invite",
    request_body = InviteUserDto,
    responses(
        (status = 200, description = "User invited successfully"),
        (status = 400, description = "Bad Request", body = ApiError),
        (status = 409, description = "User already exists", body = ApiError),
        (status = 500, description = "Internal Server Error", body = ApiError),
    ),
      params(
        ("realm_id" = i64, Path, description = "ID of the realm to invite user to")
    ),
    tag = "user",
    security(
        ("bearer_auth" = [])
    )
)]
#[debug_handler]
pub async fn invite_user_handler(
    State(state): State<Arc<AppState>>,
    Path(_realm_id): Path<i64>,
    Json(data): Json<InviteUserDto>,
) -> Result<(), ApiError> {
    let client = state.pool.get().await?;

    let existing_user = get_user_by_email(&data.email, &client).await?;
    if existing_user.is_some() {
        return Err(ApiError::UserAlreadyExists);
    }

    let invite_code = Uuid::new_v4();

    let mut redis = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let redis_invite_dto = RedisInvite {
        email: data.email.clone(),
        realm_id: data.realm_id,
        token: invite_code.to_string(),
        role_id: data.role,
        invited_by: data.user_id,
        first_name: data.first_name.clone(),
        last_name: data.last_name.clone(),
        username: data.username.clone(),
    };

    let _: () = redis
        .set_ex(
            redis_keys::invite_key(&invite_code),
            serde_json::to_string(&redis_invite_dto)?,
            60 * 60 * 24 * 7, // 7 days expiration
        )
        .await?;

    send_invite_mail::send_invite_mail(&state, &data.email, &invite_code).await?;
    Ok(())
}
