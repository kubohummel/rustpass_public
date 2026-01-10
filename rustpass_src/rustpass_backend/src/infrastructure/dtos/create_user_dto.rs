use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct CreateUserDto {
    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = 2, nullable = true)]
    pub created_by: Option<i64>,

    #[schema(example = 2)]
    pub role_id: i64,

    #[schema(example = "")]
    pub email: String,

    #[schema(example = "")]
    pub username: String,

    #[schema(example = "")]
    pub password_hash: String,

    #[schema(example = "")]
    pub password_salt: String,
}
