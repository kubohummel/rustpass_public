use crate::api::errors::api_error::ApiError;
use crate::app_state::AppState;
use lettre::{AsyncTransport, Message};

pub async fn send_token_email(
    state: AppState,
    to_email: &str,
    token: &str,
) -> Result<(), ApiError> {
    let email = Message::builder()
        .from(state.cfg.mail.account.parse()?)
        .to(to_email.parse()?)
        .subject("RustPass token")
        .body(format!("Hello,\n\nHere is your token: {}\n\nBest", token))?;

    state.mailer.send(email).await?;
    Ok(())
}
