use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct SendEmailDto {
    #[schema(example = "x@gmail.com")]
    pub to: String,
    #[schema(example = "Your verification token")]
    pub token: String,
}
