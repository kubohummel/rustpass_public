use crate::domain::models::redirect_url::redirect_url::CreateRedirectUrl;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CreateRedirectUrlDto {
    pub client_id: Uuid,
    pub url: String,
}

impl From<CreateRedirectUrl> for CreateRedirectUrlDto {
    fn from(data: CreateRedirectUrl) -> Self {
        Self {
            client_id: data.client_id,
            url: data.url,
        }
    }
}
