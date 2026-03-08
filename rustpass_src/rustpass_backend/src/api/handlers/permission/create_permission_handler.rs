use crate::api::errors::api_error::ApiError;
use crate::api::models::permission::create_permission_request::CreatePermissionRequest;
use crate::app_state::AppState;
use crate::domain::models::permission::permission::{CreatePermission, Permission};
use crate::domain::services;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/permission/client/{client_id}",
    request_body = CreatePermissionRequest,
    responses(
        (status = 200, body = Permission),
        (status = 404, description = "permission not found")
    ),
     params(
        ("realm_id" = i64, Path, description = "ID of the realm to create permissions for"),
        ("client_id" = i64, Path, description = "ID of the client to create permissions for")
    ),
    tag = "permission"
)]
#[debug_handler]
pub async fn create_permission_handler(
    State(state): State<Arc<AppState>>,
    user: AuthenticatedUser,
    Path((realm_id, client_id)): Path<(Uuid, Uuid)>,
    Json(permission_create_dto): Json<CreatePermissionRequest>,
) -> Result<Json<Permission>, ApiError> {
    let data = CreatePermission::from(permission_create_dto, user.id, realm_id, client_id);

    let permission =
        services::permission::create_permission::create_permission(state, data).await?;

    Ok(Json(permission))
}
