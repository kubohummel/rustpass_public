use crate::api::models::admin::register_admin_request::RegisterAdminRequest;
use crate::api::models::admin::register_admin_response::RegisterAdminResponse;
use crate::app_state::AppState;
use crate::domain::services::admin::register_admin::register_admin;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::sync::Arc;
use validator::Validate;

/// Register Admin
///
/// Registers a new admin using a valid invitation token.
/// The admin will be created with the role and optional realm specified in the invitation.
#[utoipa::path(
    post,
    path = "/auth/admin/register",
    request_body = RegisterAdminRequest,
    responses(
        (status = 201, description = "Admin registered successfully", body = RegisterAdminResponse),
        (status = 400, description = "Invalid request data"),
        (status = 404, description = "Registration token not found or invalid")
    ),
    tag = "auth"
)]
pub async fn register_admin_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterAdminRequest>,
) -> Response {
    // if let Err(e) = payload.validate() {
    //     return (StatusCode::BAD_REQUEST, Json(e.to_string())).into_response();
    // }

    match register_admin(state, payload).await {
        Ok(response) => (StatusCode::CREATED, Json(response)).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(e.to_string())).into_response(),
    }
}
