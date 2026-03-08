use crate::api::errors::api_error::ApiError;
use crate::domain::enums::roles::UserRole;
use crate::domain::services::auth::authentication::AuthenticatedUser;

use axum::extract::OriginalUri;
use axum::http::Method;
use axum::{extract::Request, middleware::Next, response::Response};
use std::str::FromStr;
use uuid::Uuid;

pub async fn authorize_user(
    auth_user: AuthenticatedUser,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let role = auth_user.role;
    let user_realm = auth_user.realm_id;

    if role == UserRole::SystemAdmin {
        return Ok(next.run(request).await);
    }

    // Extract the original URI before it gets modified by nested routers
    let original_path = request
        .extensions()
        .get::<OriginalUri>()
        .map(|uri| uri.path().to_string())
        .unwrap_or_else(|| request.uri().path().to_string());

    let path = original_path;

    if role == UserRole::Admin {
        if !is_accessing_own_realm(&path, user_realm)
            || is_realm_forbidden_operation(&path, request.method())
        {
            return Err(ApiError::Forbidden);
        }
        return Ok(next.run(request).await);
    }

    Err(ApiError::Forbidden)
}

fn is_accessing_own_realm(path: &str, user_realm_id: Uuid) -> bool {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if segments.len() >= 2
        && segments[0] == "realm"
        && let Ok(path_realm_id) = Uuid::from_str(segments[1])
    {
        return path_realm_id == user_realm_id;
    }

    false
}

fn is_realm_forbidden_operation(path: &str, method: &Method) -> bool {
    if *method == Method::POST && path == "/realm/create" {
        return true;
    }

    // deleting realm
    if *method == Method::DELETE {
        let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        if segments.len() == 2 && segments[0] == "realm" && Uuid::from_str(segments[1]).is_err() {
            return true;
        }
    }

    false
}
