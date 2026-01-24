use crate::app_state::AppState;
use crate::domain::errors::mail_error::MailError;
use lettre::{AsyncTransport, Message};
use std::sync::Arc;
use uuid::Uuid;

pub async fn send_admin_invite_mail(
    state: Arc<AppState>,
    to_email: &str,
    token: &Uuid,
) -> Result<(), MailError> {
    let from = state.cfg.mail.account.parse()?;
    let to = to_email.parse()?;

    let registration_url = format!("{}/admin/register/{}", state.cfg.frontend_url, token);

    let email = Message::builder()
        .from(from)
        .to(to)
        .subject("RustPass Administrator Invitation")
        .body(format!(
            "Hello,\n\nYou have been invited to join RustPass as an administrator.\n\nClick the link below to complete your registration:\n{}\n\nThis link will expire in 24 hours.\n\nBest regards,\nRustPass Team",
            registration_url
        ))?;

    state.mailer.send(email).await?;
    Ok(())
}
