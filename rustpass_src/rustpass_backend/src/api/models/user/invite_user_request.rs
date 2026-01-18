use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Deserialize, Debug, Clone, ToSchema, Validate)]
pub struct InviteUserRequest {
    #[schema(example = "joe@mama.sk")]
    #[validate(email)]
    pub email: String,

    #[schema(example = 3)]
    #[validate(range(min = 1, max = 3))]
    pub role: i64,

    #[schema(example = 1)]
    pub user_id: i64,

    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = "Joe")]
    pub first_name: String,

    #[schema(example = "Mama")]
    pub last_name: String,
    
    #[schema(example = "joemama")]
    pub username: String,
}
