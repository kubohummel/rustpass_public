use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct CreateRedirectUrlRequest {
    #[schema(example = "https://example.com/callback")]
    #[validate(url(message = "must be a valid URL"))]
    #[validate(length(
        min = 3,
        max = 2048,
        message = "URL must be between 3 and 2048 characters"
    ))]
    pub url: String,
}
