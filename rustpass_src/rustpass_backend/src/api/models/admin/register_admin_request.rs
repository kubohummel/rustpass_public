use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, Validate)]
#[validate(schema(
    function = "validate_passwords_match",
    message = "Password and password confirmation do not match"
))]
pub struct RegisterAdminRequest {
    #[schema(example = "4e901d37-c312-4343-bf91-fa6caa935d8f")]
    pub token: Uuid,

    #[schema(example = "strongpassword123")]
    pub password: String,

    #[schema(example = "strongpassword123")]
    pub password_confirm: String,
}

fn validate_passwords_match(admin: &RegisterAdminRequest) -> Result<(), ValidationError> {
    if admin.password == admin.password_confirm {
        return Ok(());
    }
    Err(ValidationError::new("passwords_must_match"))
}
