use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct TokenExchangeRequest {
    pub auth_code: String,
}

#[derive(Serialize, ToSchema)]
pub struct TokenExchangeResponse {
    pub token: String,
}
