use crate::api::models::origin_url::create_origin_url_request::CreateOriginUrlRequest;
use crate::domain::models::origin_url::origin_url::CreateOriginUrl;
use uuid::Uuid;

impl CreateOriginUrl {
    pub fn from(data: CreateOriginUrlRequest, client_id: Uuid) -> Self {
        Self {
            client_id,
            url: data.url,
        }
    }
}
