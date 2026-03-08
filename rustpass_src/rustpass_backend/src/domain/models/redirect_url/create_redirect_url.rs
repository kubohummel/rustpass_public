use crate::api::models::redirect_url::create_redirect_url_request::CreateRedirectUrlRequest;
use crate::domain::models::redirect_url::redirect_url::CreateRedirectUrl;
use uuid::Uuid;

impl CreateRedirectUrl {
    pub fn from(data: CreateRedirectUrlRequest, client_id: Uuid) -> Self {
        Self {
            client_id,
            url: data.url,
        }
    }
}
