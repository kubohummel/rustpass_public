use crate::domain::enums::roles::UserRole;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    // registered
    pub iss: String,
    pub sub: Uuid, // user_id
    pub aud: String,
    pub exp: u64,
    pub iat: u64,
    pub jti: String,

    // custom
    pub sid: String, // session id
    pub role: UserRole,
    pub realm_id: Uuid,
}
