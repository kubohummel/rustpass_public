use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::models::redirect_url::redirect_url::RedirectUrl;
use crate::infrastructure::repositories::redirect_url::*;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/client/{client_id}/redirect_url",
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("client_id" = Uuid, Path, description = "ID of the client to retrieve redirect URLs for")
    ),
    responses(
        (status = 200, body = Vec<RedirectUrl>),
        (status = 404, description = "Client not found")
    ),
    tag = "redirect_url"
)]
#[debug_handler]
pub async fn get_redirect_urls_by_client_handler(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<RedirectUrl>>, ApiError> {
    let client = state.pool.get().await?;

    let redirect_urls = get_redirect_urls_by_client(client_id, &client).await?;
    
    Ok(Json(redirect_urls))
}
