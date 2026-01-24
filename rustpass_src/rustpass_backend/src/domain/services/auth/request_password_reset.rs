use std::sync::Arc;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::domain::errors::auth_error::AuthError;
use crate::domain::services::mail::send_password_reset_email::send_password_reset_email;
use crate::infrastructure::redis::store_password_reset_token::store_password_reset_token;
use crate::infrastructure::repositories::admin::get_admin_by_email_internal;
use crate::infrastructure::repositories::user::get_user_by_email::get_user_by_email;

pub async fn request_password_reset(
    email: String,
    return_to: Option<String>,
    state: Arc<AppState>,
) -> Result<(), AuthError> {
    // Get database connection
    let db_client = state.pool.get().await?;

    // Check if user or admin exists (but don't reveal if they don't for security)
    let user_opt = get_user_by_email(&email, &db_client).await?;
    let admin_opt = if user_opt.is_none() {
        get_admin_by_email_internal(&email, &db_client).await?
    } else {
        None
    };

    if let Some(user) = user_opt {
        // Generate random token for user
        let random_token = Uuid::new_v4().to_string();
        let full_token = format!("{}:{}", email, random_token);

        // Store token in Redis with 1 hour TTL
        let ttl_seconds = 3600; // 1 hour
        store_password_reset_token(
            &state.redis_client,
            &email,
            &full_token,
            return_to.clone(),
            ttl_seconds,
        )
        .await?;

        // Send email
        send_password_reset_email(
            &state.cfg.mail,
            &email,
            &user.first_name,
            &full_token,
            &state.cfg.frontend_url,
            return_to,
        )
        .await?;
    } else if let Some(admin) = admin_opt {
        // Generate random token for admin
        let random_token = Uuid::new_v4().to_string();
        let full_token = format!("{}:{}", email, random_token);

        // Store token in Redis with 1 hour TTL
        let ttl_seconds = 3600; // 1 hour
        store_password_reset_token(
            &state.redis_client,
            &email,
            &full_token,
            return_to.clone(),
            ttl_seconds,
        )
        .await?;

        // Send email
        send_password_reset_email(
            &state.cfg.mail,
            &email,
            &admin.first_name,
            &full_token,
            &state.cfg.frontend_url,
            return_to,
        )
        .await?;
    }

    // Always return success to avoid email enumeration
    Ok(())
}
