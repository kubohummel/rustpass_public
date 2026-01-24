use std::sync::Arc;
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::SaltString;
use argon2::password_hash::rand_core::OsRng;

use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::infrastructure::redis::get_password_reset_token::get_password_reset_token;
use crate::infrastructure::redis::delete_password_reset_token::delete_password_reset_token;
use crate::infrastructure::repositories::user::update_user_password::update_user_password;
use crate::infrastructure::repositories::user::get_user_by_email::get_user_by_email;
use crate::infrastructure::repositories::admin::update_admin_password::update_admin_password;
use crate::infrastructure::repositories::admin::get_admin_by_email_internal;

pub async fn reset_password(
    token: String,
    new_password: String,
    state: Arc<AppState>,
) -> Result<(), AuthError> {
    // Parse token to get email (format: email:random_token)
    let parts: Vec<&str> = token.split(':').collect();
    if parts.len() != 2 {
        return Err(AuthError::InvalidToken);
    }
    
    let email = parts[0];

    // Get stored token from Redis
    let stored_data = get_password_reset_token(&state.redis_client, email)
        .await?
        .ok_or(AuthError::InvalidToken)?;

    // Verify token matches
    if stored_data.token != token {
        return Err(AuthError::InvalidToken);
    }

    // Get database connection
    let db_client = state.pool.get().await?;

    // Hash new password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(new_password.as_bytes(), &salt)
        .map_err(|e| AuthError::PasswordHashError(e.to_string()))?
        .to_string();

    // Try to find and update user first, then admin
    let user = get_user_by_email(email, &db_client).await?;
    
    if let Some(user) = user {
        // Update user password
        update_user_password(user.id, &password_hash, &db_client).await?;
    } else {
        // Try admin
        let admin = get_admin_by_email_internal(email, &db_client).await?;
        
        if let Some(admin) = admin {
            // Update admin password
            update_admin_password(admin.id, &password_hash, &db_client).await?;
        } else {
            return Err(AuthError::UserNotFound);
        }
    }

    // Delete token from Redis
    delete_password_reset_token(&state.redis_client, email).await?;

    Ok(())
}
