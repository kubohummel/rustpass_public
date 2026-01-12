use crate::domain::errors::login_error::LoginError;
use crate::domain::models::user::User;
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub fn verify_user_password(password: &str, user: &User) -> Result<(), LoginError> {
    let stored_hash = &user.password_hash;

    let parsed =
        PasswordHash::new(stored_hash).map_err(|_| LoginError::PasswordHashCreationError)?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| LoginError::WrongCredentials)?;

    Ok(())
}
