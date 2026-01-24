use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterAdminResponse {
    #[schema(example = "admin@example.com")]
    pub email: String,

    #[schema(example = "SystemAdmin")]
    pub role: UserRole,

    #[schema(example = "example_realm")]
    pub realm_name: Option<String>,
}
