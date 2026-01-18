use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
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
