use crate::domain::errors::client_error::ClientError;
use axum::http::StatusCode;

pub fn client_error(err: &ClientError) -> (StatusCode, &str) {
    match err {
        ClientError::ClientNotFound(_) => (StatusCode::NOT_FOUND, "Client not found"),
        ClientError::RealmNotFound(_) => (StatusCode::NOT_FOUND, "Realm not found"),
        ClientError::DatabaseQueryError(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error")
        }
        ClientError::DatabaseConnectionError(_) => {
            (StatusCode::SERVICE_UNAVAILABLE, "Database connection error")
        }
    }
}
