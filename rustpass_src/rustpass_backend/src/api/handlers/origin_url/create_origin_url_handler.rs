use crate::api::errors::api_error::ApiError;
use crate::api::models::origin_url::create_origin_url_request::CreateOriginUrlRequest;
use crate::app_state::AppState;
use crate::domain::models::origin_url::origin_url::{CreateOriginUrl, OriginUrl};
use crate::domain::services;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/client/{client_id}/origin_url/create",
    request_body = CreateOriginUrlRequest,
    responses(
        (status = 200, body = OriginUrl),
        (status = 404, description = "Client not found")
    ),
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("client_id" = Uuid, Path, description = "ID of the client to create origin URL for")
    ),
    tag = "origin_url"
)]
#[debug_handler]
pub async fn create_origin_url_handler(
    State(state): State<Arc<AppState>>,
    _user: AuthenticatedUser,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
    Json(origin_url_create_dto): Json<CreateOriginUrlRequest>,
) -> Result<Json<OriginUrl>, ApiError> {
    let data = CreateOriginUrl::from(origin_url_create_dto, client_id);

    let origin_url =
        services::origin_url::create_origin_url::create_origin_url(state, data).await?;

    Ok(Json(origin_url))
}
