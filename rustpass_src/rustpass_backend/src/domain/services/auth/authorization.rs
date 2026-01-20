use std::str::FromStr;
use crate::api::errors::api_error::ApiError;
use crate::domain::enums::roles::UserRole;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use axum::http::Method;
use axum::{extract::Request, middleware::Next, response::Response};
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

    let path = request.uri().path();

    if role == UserRole::Admin {
        if !is_accessing_own_realm(path, user_realm)
            || is_realm_forbidden_operation(path, request.method())
        {
            return Err(ApiError::Forbidden);
        }
        return Ok(next.run(request).await);
    }

    // only allowed to GET and PUT their own user data
    if role == UserRole::User {
        match request.method() {
            &Method::GET | &Method::PUT => {
                if is_accessing_own_user_data(path, user_realm, auth_user.id) {
                    return Ok(next.run(request).await);
                }
            }
            _ => {}
        }
        return Err(ApiError::Forbidden);
    }

    Err(ApiError::Forbidden)
}

fn is_accessing_own_realm(path: &str, user_realm_id: Uuid) -> bool {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if segments.len() >= 2
        && segments[0] == "realm"
        && let Ok(path_realm_id) =  Uuid::from_str(segments[1])
    {
        return path_realm_id == user_realm_id;
    }

    false
}

fn is_realm_forbidden_operation(path: &str, method: &Method) -> bool {
    // creating realm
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

fn is_accessing_own_user_data(path: &str, realm_id: Uuid, user_id: Uuid) -> bool {
    // has to be /realm/{realm_id}/user/{user_id}
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if segments.len() != 4 {
        return false;
    }

    if segments[0] != "realm" || segments[2] != "user" {
        return false;
    }

    segments[1] == realm_id.to_string() && segments[3] == user_id.to_string()
}
