use crate::domain::errors::auth_error::AuthError;
use crate::domain::models::user::User;
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub fn verify_user_password(password: &str, user: &User) -> Result<(), AuthError> {
    let stored_hash = &user.password_hash;

    let parsed =
        PasswordHash::new(stored_hash).map_err(|_| AuthError::PasswordHashCreationError)?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| AuthError::WrongCredentials)?;

    Ok(())
}
