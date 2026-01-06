use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: i64,
    pub realm_id: i64,
    pub role_id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub password_salt: String,
}
