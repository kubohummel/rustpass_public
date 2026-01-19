use crate::domain::enums::roles::UserRole;
use chrono::NaiveDateTime;
use utoipa::ToSchema;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, ToSchema)]
pub struct User {
    #[schema(example = 1)]
    pub id: i64,

    #[schema(example = 1)]
    pub realm_id: i64,

    #[schema(example = 2)]
    pub role_id: i64,

    #[schema(example = "johndoe")]
    pub username: String,

    #[schema(example = "")]
    pub email: String,

    #[schema(example = "John")]
    pub first_name: String,

    #[schema(example = "Doe")]
    pub last_name: String,

    #[schema(
        value_type = String,
        format = "date-time",
        example = "2024-01-01T12:30:00"
    )]
    pub created_at: NaiveDateTime,

    #[schema(example = 1)]
    pub created_by: Option<i64>,
}

impl From<crate::domain::models::user::User> for User {
    fn from(user: crate::domain::models::user::User) -> Self {
        User {
            id: user.id,
            realm_id: user.realm_id,
            role_id: user.role_id as i64,
            username: user.username,
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            created_at: user.created_at,
            created_by: user.created_by,
        }
    }
}
