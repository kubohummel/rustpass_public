use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(serde::Deserialize, Serialize, Debug, Clone, ToSchema, Validate)]
pub struct LoginRequest {
    #[schema(example = "johndoe")]
    #[validate(email(message = "Invalid email format"))]
    pub email: String,

    #[schema(example = "strongpassword123")]
    pub password: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, ToSchema)]
pub struct AuthResult {
    #[schema(example = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...")]
    pub token: String,

    #[schema(example = "dGhpcy1pcz1hLXJlZnJlc2gtdG9rZW4tZXhhbXBsZQ==")]
    pub refresh_token: String,

    #[schema(example = 3600)]
    pub ttl: u64,
}

#[derive(Debug, Clone, serde::Deserialize, ToSchema)]
pub struct RefreshRequest {
    #[schema(example = "dGhpcy1pcz1hLXJlZnJlc2gtdG9rZW4tZXhhbXBsZQ==")]
    pub refresh_token: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, ToSchema)]
pub struct MfaRequiredResponse {
    #[schema(example = "j***@ex***le.com")]
    pub masked_email: String,

    #[schema(example = "a1b2c3d4-e5f6-7890-abcd-ef1234567890")]
    pub mfa_session_token: String,
}

#[derive(Debug, Clone, serde::Deserialize, ToSchema)]
pub struct MfaVerifyRequest {
    #[schema(example = "a1b2c3d4-e5f6-7890-abcd-ef1234567890")]
    pub mfa_session_token: String,

    #[schema(example = "123456")]
    pub code: String,
}

impl IntoResponse for AuthResult {
    fn into_response(self) -> Response {
        axum::Json(self).into_response()
    }
}
