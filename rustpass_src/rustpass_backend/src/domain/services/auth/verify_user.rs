use crate::domain::{errors::auth_error::AuthError};
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub fn verify_admin_password(password: &str, password_hash: &str) -> Result<(), AuthError> {
    let parsed =
        PasswordHash::new(password_hash).map_err(|_| AuthError::PasswordHashCreationError)?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| AuthError::WrongCredentials)?;

    Ok(())
}
