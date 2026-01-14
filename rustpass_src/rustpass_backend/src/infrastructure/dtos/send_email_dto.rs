use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct SendEmailDto {
    #[schema(example = "x@gmail.com")]
    pub to: String,

    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub token: Uuid,
}
