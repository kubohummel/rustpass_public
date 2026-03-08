use axum::http::StatusCode;

use crate::domain::errors::admin_error::AdminError;

pub fn admin_error(err: &AdminError) -> (StatusCode, &'static str) {
    match err {
        AdminError::AdminNotFound(_) => (StatusCode::NOT_FOUND, "Admin not found"),
        AdminError::RealmNotFound => (StatusCode::NOT_FOUND, "Realm not found"),
        AdminError::DatabaseQueryError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
        AdminError::DatabaseConnectionError(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error")
        }
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    }
}
