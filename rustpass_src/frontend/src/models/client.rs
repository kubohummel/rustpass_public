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
pub struct Url {
    pub id: Uuid,
    pub client_id: Uuid,
    pub url: String,
}

#[derive(Serialize)]
pub struct CreateUrlRequest {
    pub url: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum UrlType {
    Redirect,
    Origin,
}

impl UrlType {
    pub fn label(&self) -> &str {
        match self {
            Self::Redirect => "Redirect URL",
            Self::Origin => "Origin URL",
        }
    }

    pub fn endpoint_segment(&self) -> &str {
        match self {
            Self::Redirect => "redirect_url",
            Self::Origin => "origin_url",
        }
    }

    pub fn placeholder(&self) -> &str {
        match self {
            Self::Redirect => "https://app.com/callback",
            Self::Origin => "https://app.com",
        }
    }
}
