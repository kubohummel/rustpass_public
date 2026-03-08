use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct OriginUrl {
    #[schema(example = "")]
    pub id: Uuid,

    #[schema(example = "")]
    pub client_id: Uuid,

    #[schema(example = "https://example.com")]
    pub url: String,
}

pub struct CreateOriginUrl {
    pub client_id: Uuid,
    pub url: String,
}
