use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterUserResponse {
    #[schema(example = "example@example.com")]
    pub email: String,

    #[schema(example = "example_realm")]
    pub realm_name: String,
}
