use std::sync::Arc;
use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}",
    params(("realm_id" = i64, Path, description = "The ID of the realm to delete", example = 1)),
    responses(
        (status = 204, description = "Realm deleted successfully with all users, permissions and groups"),
        (status = 404, description = "Realm not found")
    ),
    tag = "realm"
)]
#[debug_handler]
pub async fn delete_realm_handler(
    State(state): State<Arc<AppState>>,
    Path(realm_id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    crate::infrastructure::repositories::realm::delete_realm(realm_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
