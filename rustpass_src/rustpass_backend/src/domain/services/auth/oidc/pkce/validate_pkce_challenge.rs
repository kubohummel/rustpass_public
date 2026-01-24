use crate::domain::errors::oidc_error::OidcError;

pub fn validate_pkce_challenge(challenge: &str) -> Result<(), OidcError> {
    let len = challenge.len();

    // RFC 7636 allows 43..128 characters for the code verifier/challenge strings.
    // For S256 challenges specifically, 43 chars is the practical minimum.
    if !(43..=128).contains(&len) {
        return Err(OidcError::InvalidRequest(
            "pkce_challenge_length".to_string(),
        )); // or InvalidPkce if you have it
    }

    // Must be base64url charset only: ALPHA / DIGIT / "-" / "_" (no "=" padding)
    if !challenge
        .bytes()
        .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
    {
        return Err(OidcError::InvalidRequest(
            "pkce_challenge_charset".to_string(),
        ));
    }

    Ok(())
}
