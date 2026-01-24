use crate::domain::{errors::auth_error::AuthError, models::admin::AdminWithPassword};
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub fn verify_admin_password(password: &str, admin: &AdminWithPassword) -> Result<(), AuthError> {
    let stored_hash = &admin.password_hash;

    let parsed =
        PasswordHash::new(stored_hash).map_err(|_| AuthError::PasswordHashCreationError)?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| AuthError::WrongCredentials)?;

    Ok(())
}
