use crate::api::error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::permission::Permission;
use crate::infrastructure::repositories::permission::get_permissions_by_realm;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;

#[debug_handler]
pub async fn get_permissions_by_realm_handler(
    Path(realm_id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Permission>>, ApiError> {
    let client = state.pool.get().await?;

    let permissions = get_permissions_by_realm(realm_id, &client).await?;

    let permissions: Vec<Permission> = permissions.into_iter().map(Permission::from).collect();

    Ok(Json(permissions))
}
