use chrono::NaiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, ToSchema)]
pub struct UserResponse {
    #[schema(example = "")]
    pub id: Uuid,

    #[schema(example = "")]
    pub realm_id: Uuid,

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

    #[schema(example = "")]
    pub created_by: Option<Uuid>,
}

impl From<crate::domain::models::user::User> for UserResponse {
    fn from(user: crate::domain::models::user::User) -> Self {
        UserResponse {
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
