use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RedisInvite {
    pub email: String,
    pub realm_id: i64,
    pub token: String,
}
