use crate::domain::errors::oidc_error::OidcError;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum Prompt {
    Default,
    None,
    Login,
}
impl Prompt {
    pub(crate) fn parse(raw: Option<String>) -> Result<Self, OidcError> {
        match raw.unwrap_or_default().trim() {
            "" => Ok(Prompt::Default),
            "none" => Ok(Prompt::None),
            "login" => Ok(Prompt::Login),
            _ => Err(OidcError::InvalidRequest("prompt".to_string())),
        }
    }
}
