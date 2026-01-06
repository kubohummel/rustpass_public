use chrono::NaiveDateTime;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct User {
    pub id: i64,
    pub realm_id: i64,
    pub role_id: i64,
    pub username: String,
    pub email: String,
    pub created_at: NaiveDateTime,
    pub created_by: Option<i64>,
}

impl From<crate::domain::models::user::User> for User {
    fn from(user: crate::domain::models::user::User) -> Self {
        User {
            id: user.id,
            realm_id: user.realm_id,
            role_id: user.role_id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
            created_by: user.created_by,
        }
    }
}
