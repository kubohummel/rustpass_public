use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use lettre::{AsyncTransport, Message};
use std::sync::Arc;

pub async fn send_mfa_code_mail(
    state: Arc<AppState>,
    to_email: &str,
    code: &str,
) -> Result<(), ApiError> {
    let from = state.cfg.mail.account.parse()?;
    let to = to_email.parse()?;

    let email = Message::builder()
        .from(from)
        .to(to)
        .subject("Your Login Verification Code")
        .body(format!(
            "Your verification code is: {}\n\nThis code will expire in 5 minutes.\n\nIf you did not attempt to log in, please ignore this email.",
            code
        ))?;

    state.mailer.send(email).await?;
    Ok(())
}
