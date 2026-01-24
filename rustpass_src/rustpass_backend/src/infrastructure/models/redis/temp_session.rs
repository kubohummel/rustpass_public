use crate::domain::models::oidc::validated_auth::ValidatedOidcAuth;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TempSession {
    pub id: Uuid,
    pub expires_at: u64,
    pub validated_auth: Option<ValidatedOidcAuth>,
}

impl TempSession {
    pub fn new(validated_auth: Option<ValidatedOidcAuth>) -> Self {
        TempSession {
            id: Uuid::new_v4(),
            expires_at: 3600, // 1 hour expiry
            validated_auth,
        }
    }
}
