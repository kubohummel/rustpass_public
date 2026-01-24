use serde::Deserialize;

#[derive(Deserialize)]
pub struct OidcLoginPayload {
    pub email: String,
    pub password: String,
}
