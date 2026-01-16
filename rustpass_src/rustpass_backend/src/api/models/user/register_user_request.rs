use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, Validate)]
#[validate(schema(
    function = "validate_passwords_match",
    message = "Password and password confirmation do not match"
))]
pub struct RegisterUserRequest {
    #[schema(example = "4e901d37-c312-4343-bf91-fa6caa935d8f")]
    pub token: Uuid,

    #[schema(example = "ferko")]
    #[validate(length(
        min = 3,
        max = 50,
        message = "Username must be between 3 and 50 characters"
    ))]
    pub username: String,

    #[schema(example = "Ferko")]
    #[validate(length(
        min = 2,
        max = 100,
        message = "First name must be between 2 and 100 characters"
    ))]
    pub first_name: String,

    #[schema(example = "Pizda")]
    #[validate(length(
        min = 2,
        max = 100,
        message = "Last name must be between 2 and 100 characters"
    ))]
    pub last_name: String,

    #[schema(example = "strongpassword123")]
    pub password: String,

    #[schema(example = "strongpassword123")]
    pub password_confirm: String,
}

fn validate_passwords_match(user: &RegisterUserRequest) -> Result<(), ValidationError> {
    if user.password == user.password_confirm {
        return Ok(());
    }
    Err(ValidationError::new("passwords_must_match"))
}
