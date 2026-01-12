use axum::response::IntoResponse;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(serde::Deserialize, Serialize, Debug, Clone, ToSchema)]
pub struct LoginRequest {
    #[schema(example = "johndoe")]
    pub username: String,
    
    #[schema(example = "strongpassword123")]
    pub password: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, ToSchema)]
pub struct LoginResult {
    #[schema(example = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...")]
    pub token: String,

    #[schema(example = "dGhpcy1pcz1hLXJlZnJlc2gtdG9rZW4tZXhhbXBsZQ==")]
    pub refresh_token: String,

    #[schema(example = 3600)]
    pub ttl: u64,
}

impl IntoResponse for LoginResult {
    fn into_response(self) -> axum::response::Response {
        axum::Json(self).into_response()
    }
}

