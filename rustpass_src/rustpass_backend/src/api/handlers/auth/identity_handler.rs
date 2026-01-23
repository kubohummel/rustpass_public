use crate::api::errors::api_error::ApiError;
use crate::api::models::auth::identity_response::IdentityResponse;
use crate::app_state::AppState;
use crate::domain::errors::admin_error::AdminError;
use crate::domain::services::admin::get_admin_by_id::get_admin_by_id;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use axum::Json;
use axum::extract::State;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/auth/identity",
    responses(
        (status = 200, description = "Returns the identity of the authenticated user", body = IdentityResponse),
        (status = 401, description = "Unauthorized", body = ApiError),
        (status = 404, description = "User not found", body = ApiError),
        (status = 500, description = "Internal server error", body = ApiError),
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "auth",
)]
pub async fn identity_handler(
    State(state): State<Arc<AppState>>,
    user: AuthenticatedUser,
) -> Result<Json<IdentityResponse>, ApiError> {
    let admin = get_admin_by_id(state, user.id)
        .await?
        .ok_or(AdminError::AdminNotFound(user.id))?;

    Ok(Json(IdentityResponse::from(admin)))
}
