use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::identity_response::IdentityResponse;
use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::services;
use axum::Json;
use axum::extract::{Path, Query, State};
use std::sync::Arc;
use tower_cookies::{Cookie, Cookies};
use uuid::Uuid;
use crate::domain::models::sso::auth_query::OidcAuthQuery;

#[utoipa::path(
    get,
    path = "/realm/{realm_id}/protocol/openid-connect/auth",
    params(("realm_id" = Uuid, Path, description = "The ID of the realm to get auth from", example = "")),
    responses(
        (status = 200, description = "Returns temporary code", body = IdentityResponse),
        (status = 500, description = "Internal server error", body = ApiError),
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "auth",
)]
pub async fn oidc_auth_handler(
    State(state): State<Arc<AppState>>,
    cookies: Cookies,
    Path(realm_id): Path<Uuid>,
    Query(q): Query<OidcAuthQuery>,
) -> Result<Json<IdentityResponse>, ApiError> {//this is not a good return type
    let user = services::user::get_user_by_id::get_user_by_id(state, user.id)
        .await?
        .ok_or(UserError::UserNotFound)?;

    Ok(Json(IdentityResponse::from(user)))
}
