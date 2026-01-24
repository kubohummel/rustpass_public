use crate::domain::enums::roles::UserRole;

pub struct Admin {
    pub id: uuid::Uuid,
    pub first_name: String,
    pub email: String,
    pub last_name: String,
    pub role: UserRole,
    pub realm_id: Option<uuid::Uuid>,
    pub created_at: chrono::NaiveDateTime,
}

pub struct AdminWithPassword {
    pub id: uuid::Uuid,
    pub first_name: String,
    pub email: String,
    pub last_name: String,
    pub role: UserRole,
    pub realm_id: Option<uuid::Uuid>,
    pub created_at: chrono::NaiveDateTime,
    pub password_hash: String,
}

pub struct CreateAdmin {
    pub first_name: String,
    pub email: String,
    pub last_name: String,
    pub role: UserRole,
    pub realm_id: Option<uuid::Uuid>,
    pub password_hash: String,
}
