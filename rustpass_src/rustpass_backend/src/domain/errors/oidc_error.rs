use thiserror::Error;

#[derive(Debug, Error)]
pub enum OidcError {
    #[error("Invalid OIDC request")]
    InvalidRequest,

    #[error("Unauthorized client")]
    UnauthorizedClient,

    #[error("Access denied, the resource owner or authorization server denied the request")]
    AccessDenied,
}

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for OidcError {
    fn into_response(self) -> Response {
        let status = match self {
            OidcError::InvalidRequest => StatusCode::BAD_REQUEST,

            OidcError::UnauthorizedClient => StatusCode::UNAUTHORIZED,
            OidcError::AccessDenied => StatusCode::FORBIDDEN, //todo idk
        };

        (status, self.to_string()).into_response()
    }
}
