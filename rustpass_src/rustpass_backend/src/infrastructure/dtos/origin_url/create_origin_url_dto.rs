use crate::domain::models::origin_url::origin_url::CreateOriginUrl;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CreateOriginUrlDto {
    pub client_id: Uuid,
    pub url: String,
}

impl From<CreateOriginUrl> for CreateOriginUrlDto {
    fn from(data: CreateOriginUrl) -> Self {
        Self {
            client_id: data.client_id,
            url: data.url,
        }
    }
}
