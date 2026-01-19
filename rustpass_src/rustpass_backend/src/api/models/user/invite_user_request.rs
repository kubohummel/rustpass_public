use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct InviteUserRequest {
    #[schema(example = "joe@mama.sk")]
    #[validate(email)]
    pub email: String,

    #[schema(example = 3)]
    #[validate(range(min = 1, max = 3))]
    pub role: i64,

    #[schema(example = "")]
    pub user_id: Uuid,

    #[schema(example = "")]
    pub realm_id: Uuid,

    #[schema(example = "Joe")]
    pub first_name: String,

    #[schema(example = "Mama")]
    pub last_name: String,
    
    #[schema(example = "joemama")]
    pub username: String,
}
