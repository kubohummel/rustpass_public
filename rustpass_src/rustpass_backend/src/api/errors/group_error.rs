use crate::domain::errors::group_error::GroupError;
use axum::http::StatusCode;

pub fn group_error(err: &GroupError) -> (StatusCode, &'static str) {
    match err {
        GroupError::GroupAlreadyExists(name) => {
            eprintln!("The group already exists: {}", name);
            (
                StatusCode::CONFLICT,
                format!("The group with name {} already exists", name)
                    .as_str()
                    .to_owned()
                    .leak(),
            )
        }
        GroupError::DatabaseQueryError(err) => {
            eprintln!("Database query error: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database operation failed",
            )
        }
        GroupError::DatabaseConnectionError(err) => {
            eprintln!("Database connection error: {}", err);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Database connection failed",
            )
        }
        GroupError::GroupNotFound => {
            eprintln!("Group not found error");
            (StatusCode::NOT_FOUND, "The group was not found")
        }
    }
}
