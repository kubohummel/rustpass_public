use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
pub struct TokenExchangeRequest {
    pub auth_code: Uuid,
}

#[derive(Serialize, ToSchema)]
pub struct TokenExchangeResponse {
    pub token: String,
}
