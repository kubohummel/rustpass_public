use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::origin_url::origin_url::OriginUrl;
use crate::infrastructure::repositories::origin_url::*;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/client/{client_id}/origin_url",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("client_id" = Uuid, Path, description = "ID of the client to retrieve origin URLs for")
    ),
    responses(
        (status = 200, body = Vec<OriginUrl>),
        (status = 404, description = "Client not found")
    ),
    tag = "origin_url"
)]
#[debug_handler]
pub async fn get_origin_urls_by_client_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<OriginUrl>>, ApiError> {
    let client = state.pool.get().await?;

    let origin_urls = get_origin_urls_by_client(client_id, &client).await?;

    Ok(Json(origin_urls))
}
