use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::models::claim::Claims;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use std::collections::HashSet;

pub async fn validate_jwt(jwt: &str, secret: &[u8]) -> Result<Claims, AuthError> {
    let decoding_key = DecodingKey::from_secret(secret);
    let mut validation = Validation::new(Algorithm::HS256);
    let mut aud = HashSet::new();
    aud.insert("rustpass_audience".to_string());
    validation.aud = Some(aud);

    let token_data = decode::<Claims>(jwt, &decoding_key, &validation)?;
    Ok(token_data.claims)
}
