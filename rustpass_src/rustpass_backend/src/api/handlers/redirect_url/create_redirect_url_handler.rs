use crate::api::errors::api_error::ApiError;
use crate::api::models::redirect_url::create_redirect_url_request::CreateRedirectUrlRequest;
use crate::app_state::AppState;
use crate::domain::models::redirect_url::redirect_url::{CreateRedirectUrl, RedirectUrl};
use crate::domain::services;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/realm/{realm_id}/client/{client_id}/redirect_url/create",
    request_body = CreateRedirectUrlRequest,
    responses(
        (status = 200, body = RedirectUrl),
        (status = 404, description = "Client not found")
    ),
    params(
        ("realm_id" = Uuid, Path, description = "ID of the realm"),
        ("client_id" = Uuid, Path, description = "ID of the client to create redirect URL for")
    ),
    tag = "redirect_url"
)]
#[debug_handler]
pub async fn create_redirect_url_handler(
    State(state): State<Arc<AppState>>,
    _user: AuthenticatedUser,
    Path((_realm_id, client_id)): Path<(Uuid, Uuid)>,
    Json(redirect_url_create_dto): Json<CreateRedirectUrlRequest>,
) -> Result<Json<RedirectUrl>, ApiError> {
    let data = CreateRedirectUrl::from(redirect_url_create_dto, client_id);

    let redirect_url =
        services::redirect_url::create_redirect_url::create_redirect_url(state, data).await?;

    Ok(Json(redirect_url))
}
