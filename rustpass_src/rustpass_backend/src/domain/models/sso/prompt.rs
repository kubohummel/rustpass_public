use crate::domain::errors::auth_error::AuthError;

#[derive(Debug, Clone, Copy)]
pub enum Prompt {
    Default,
    None,
    Login,
}
impl Prompt {
    fn parse(raw: Option<&str>) -> Result<Self, AuthError> {
        match raw.unwrap_or("").trim() {
            "" => Ok(Prompt::Default),
            "none" => Ok(Prompt::None),
            "login" => Ok(Prompt::Login),
            _ => Err(AuthError::InvalidRequest("prompt")),
        }
    }
}
