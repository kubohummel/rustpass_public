use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub created_at: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct CreateClientDto {
    pub realm_id: Uuid,
    pub name: String,
    pub description: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct RedirectUrl {
    pub id: Uuid,
    pub client_id: Uuid,
    pub url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct OriginUrl {
    pub id: Uuid,
    pub client_id: Uuid,
    pub url: String,
}
