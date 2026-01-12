use axum::response::IntoResponse;

// TODO asi to validovat nejako
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LoginResult {
    pub token: String,
    pub refresh_token: String,
    pub ttl: u64,
}

impl IntoResponse for LoginResult {
    fn into_response(self) -> axum::response::Response {
        axum::Json(self).into_response()
    }
}
