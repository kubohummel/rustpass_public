use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone, Validate)]
pub struct CreatePermissionDto {
    pub realm_id: i64,
    pub created_by: i64,

    #[validate(length(
        min = 3,
        max = 255,
        message = "name of the permission must be between 3 and 255 characters"
    ))]
    pub name: String,
    pub description: String,
}
