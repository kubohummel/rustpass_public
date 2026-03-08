use crate::domain::errors::oidc_error::OidcError;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// Verify PKCE for S256 method:
/// expected_challenge == BASE64URL_NO_PAD(SHA256(code_verifier))
pub fn verify_pkce_s256(code_verifier: String, expected_challenge: &str) -> Result<(), OidcError> {
    // Optional: validate verifier length per RFC7636 (43..128)
    let len = code_verifier.len();
    if !(43..=128).contains(&len) {
        return Err(OidcError::InvalidGrant);
    }

    // SHA256(verifier)
    let hash = Sha256::digest(code_verifier.as_bytes());

    // base64url(no padding)
    let computed = URL_SAFE_NO_PAD.encode(hash);

    // constant-time compare (prevents timing attacks)
    if computed
        .as_bytes()
        .ct_eq(expected_challenge.as_bytes())
        .unwrap_u8()
        != 1
    {
        return Err(OidcError::InvalidGrant);
    }

    Ok(())
}
