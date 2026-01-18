use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct RedisInvite {
    pub email: String,
    pub realm_id: i64,
    pub token: String,
    pub invited_by: i64,
    pub role_id: i64,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
}
