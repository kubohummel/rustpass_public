use serde::Serialize;
use utoipa::ToSchema;
use chrono::NaiveDateTime;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct User {
    #[schema(example = 1)]
    pub id: i64,

    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = 2)]
    pub role_id: i64,

    #[schema(example = "johndoe")]
    pub username: String,

    #[schema(example = "fuck@you.bs")]
    pub email: String,

    #[schema(example = "hashed_password")]
    pub password_hash: String,

    #[schema(example = "random_salt")]
    pub password_salt: String,
    pub created_at: NaiveDateTime,
    pub created_by: Option<i64>,
}
