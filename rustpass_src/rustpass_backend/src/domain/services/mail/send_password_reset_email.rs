use lettre::{Message, SmtpTransport, Transport};
use lettre::message::{header, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;

use crate::app_config::MailConfig;
use crate::domain::errors::auth_error::AuthError;

pub async fn send_password_reset_email(
    mail_config: &MailConfig,
    recipient_email: &str,
    recipient_name: &str,
    reset_token: &str,
    frontend_url: &str,
    return_to: Option<String>,
) -> Result<(), AuthError> {
    // URL encode the token to handle special characters like ':'
    let encoded_token = urlencoding::encode(reset_token);
    
    // Build reset URL with optional return_to parameter
    let reset_url = if let Some(return_path) = return_to {
        format!("{}/reset-password/{}?return_to={}", frontend_url, encoded_token, urlencoding::encode(&return_path))
    } else {
        format!("{}/reset-password/{}", frontend_url, encoded_token)
    };
    
    let html_body = format!(
        r#"
        <!DOCTYPE html>
        <html>
        <head>
            <meta charset="UTF-8">
            <title>Password Reset</title>
        </head>
        <body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
            <div style="max-width: 600px; margin: 0 auto; padding: 20px;">
                <h2 style="color: #2c3e50;">Password Reset Request</h2>
                <p>Hi {},</p>
                <p>We received a request to reset your password. Click the button below to reset it:</p>
                <div style="text-align: center; margin: 30px 0;">
                    <a href="{}" style="background-color: #3498db; color: white; padding: 12px 30px; text-decoration: none; border-radius: 5px; display: inline-block;">Reset Password</a>
                </div>
                <p>Or copy and paste this link into your browser:</p>
                <p style="word-break: break-all; color: #3498db;">{}</p>
                <p>This link will expire in 1 hour.</p>
                <p>If you didn't request a password reset, please ignore this email.</p>
                <hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
                <p style="font-size: 12px; color: #999;">This is an automated email, please do not reply.</p>
            </div>
        </body>
        </html>
        "#,
        recipient_name, reset_url, reset_url
    );

    let plain_body = format!(
        "Hi {},\n\nWe received a request to reset your password.\n\nClick this link to reset it: {}\n\nThis link will expire in 1 hour.\n\nIf you didn't request a password reset, please ignore this email.",
        recipient_name, reset_url
    );

    let email = Message::builder()
        .from(
            format!("RustPass <{}>", mail_config.account)
                .parse()
                .map_err(|e: lettre::address::AddressError| {
                    AuthError::MailError(e.to_string())
                })?,
        )
        .to(format!("{} <{}>", recipient_name, recipient_email)
            .parse()
            .map_err(|e: lettre::address::AddressError| {
                AuthError::MailError(e.to_string())
            })?)
        .subject("Password Reset Request")
        .multipart(
            MultiPart::alternative()
                .singlepart(
                    SinglePart::builder()
                        .header(header::ContentType::TEXT_PLAIN)
                        .body(plain_body),
                )
                .singlepart(
                    SinglePart::builder()
                        .header(header::ContentType::TEXT_HTML)
                        .body(html_body),
                ),
        )
        .map_err(|e| AuthError::MailError(e.to_string()))?;

    let creds = Credentials::new(
        mail_config.account.clone(),
        mail_config.password.clone(),
    );

    let mailer = SmtpTransport::relay(&mail_config.smtp_server)
        .map_err(|e| AuthError::MailError(e.to_string()))?
        .credentials(creds)
        .build();

    mailer
        .send(&email)
        .map_err(|e| AuthError::MailError(e.to_string()))?;

    Ok(())
}
