use lettre::address::AddressError;
use lettre::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MailError {
    #[error("Failed to send email: {0}")]
    SendError(#[from] lettre::transport::smtp::Error),

    #[error("Invalid email address: {0}")]
    InvalidAddress(#[from] AddressError),

    #[error("Email construction error: {0}")]
    EmailConstructionError(#[from] Error),
}
