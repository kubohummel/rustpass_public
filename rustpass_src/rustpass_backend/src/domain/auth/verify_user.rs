use crate::domain::errors::redis_error::RedisError;
use crate::domain::models::user::User;
use argon2::password_hash::Error;
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub fn verify_user_password(password: &str, user: &User) -> Result<(), RedisError> {
    let stored_hash = &user.password_hash;

    let parsed =
        PasswordHash::new(stored_hash).map_err(|_| RedisError::PasswordHashCreationError)?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|e| match e {
            Error::Password => RedisError::WrongCredentials,
            _ => RedisError::PasswordHashCreationError,
        })?;

    Ok(())
}
