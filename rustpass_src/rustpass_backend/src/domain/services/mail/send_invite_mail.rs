use crate::app_state::AppState;
use crate::domain::errors::mail_error::MailError;
use lettre::{AsyncTransport, Message};
use uuid::Uuid;

pub async fn send_invite_mail(
    state: &AppState,
    to_email: &str,
    token: &Uuid,
) -> Result<(), MailError> {
    let from = state.cfg.mail.account.parse()?;

    let to = to_email.parse()?;

    let email = Message::builder()
        .from(from)
        .to(to)
        .subject("RustPass token")
        .body(format!("Hello,\n\nHere is your token: {}\n\nBest", token))?;

    state.mailer.send(email).await?;
    Ok(())
}
