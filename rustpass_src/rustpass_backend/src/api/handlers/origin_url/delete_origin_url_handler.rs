use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::infrastructure::repositories::origin_url::delete_origin_url;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    delete,
    path = "/realm/{realm_id}/client/{client_id}/origin_url/{origin_url_id}",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("client_id" = Uuid, Path, description = "ID of the client"),
        ("origin_url_id" = Uuid, Path, description = "ID of the origin URL to delete")
    ),
    responses(
        (status = 204, description = "Origin URL deleted successfully"),
        (status = 404, description = "Origin URL not found")
    ),
    tag = "origin_url"
)]
#[debug_handler]
pub async fn delete_origin_url_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, _client_id, origin_url_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    let client = state.pool.get().await?;

    delete_origin_url(origin_url_id, &client).await?;

    Ok(StatusCode::NO_CONTENT)
}
