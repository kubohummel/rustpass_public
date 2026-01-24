use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::enums::roles::UserRole;

#[derive(Debug, Serialize, ToSchema, Clone, Deserialize)]
pub struct AdminResponse {
    pub id: Uuid,
    pub realm_id: Option<Uuid>,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    #[schema(
        value_type = String,
        format = "date-time",
        example = "2024-01-01T12:30:00"
    )]
    pub created_at: NaiveDateTime,
}

impl From<crate::domain::models::admin::Admin> for AdminResponse {
    fn from(admin: crate::domain::models::admin::Admin) -> Self {
        Self {
            id: admin.id,
            realm_id: admin.realm_id,
            email: admin.email,
            first_name: admin.first_name,
            last_name: admin.last_name,
            role: admin.role,
            created_at: admin.created_at,
        }
    }
}
