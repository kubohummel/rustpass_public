use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use crate::domain::enums::roles::UserRole;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use axum::extract::State;
use axum::http::Method;
use axum::{extract::Request, middleware::Next, response::Response};
use std::sync::Arc;

pub async fn authorize_user(
    State(state): State<Arc<AppState>>,
    auth_user: AuthenticatedUser,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let role = auth_user.role;
    let user_realm = auth_user.realm_id;

    // božský mód
    if role == UserRole::SuperUser {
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
                if is_accessing_own_user_data(path, &user_realm.to_string(), &auth_user.id) {
                    return Ok(next.run(request).await);
                }
            }
            _ => {}
        }
        return Err(ApiError::Forbidden);
    }

    Err(ApiError::Forbidden)
}

fn is_accessing_own_realm(path: &str, user_realm_id: i64) -> bool {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if segments.len() >= 2 && segments[0] == "realm" {
        if let Ok(path_realm_id) = segments[1].parse::<i64>() {
            return path_realm_id == user_realm_id;
        }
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
        let segments: Vec<&str> = path.split('/').collect();
        if segments.len() == 3 && segments[1] == "realm" {
            if segments[2].parse::<i64>().is_ok() {
                return true;
            }
        }
    }

    false
}

fn is_accessing_own_user_data(path: &str, realm_id: &str, user_id: &str) -> bool {
    // has to be /realm/{realm_id}/user/{user_id}
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if segments.len() != 4 {
        return false;
    }

    if segments[0] != "realm" || segments[2] != "user" {
        return false;
    }

    segments[1] == realm_id && segments[3] == user_id
}
