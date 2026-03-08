use crate::domain::models::oidc::pkce::Pkce;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthCodeMetaData {
    pub user_id: Uuid,
    pub client_id: Uuid,
    pub redirect_uri: String,
    pub state: Option<String>,
    pub nonce: Option<String>,
    pub pkce: Option<Pkce>,
    pub scopes: Vec<String>,
    pub auth_time: i64,
}
