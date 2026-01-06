use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use crate::infrastructure::repositories::permission::*;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[debug_handler]
pub async fn create_permission_handler(
    State(state): State<AppState>,
    Json(permission_create_dto): Json<CreatePermissionDto>,
) -> Result<Json<Permission>, StatusCode> {
    let client = state
        .pool
        .get()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let permission = create_permission(permission_create_dto, &client)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(permission))
}
