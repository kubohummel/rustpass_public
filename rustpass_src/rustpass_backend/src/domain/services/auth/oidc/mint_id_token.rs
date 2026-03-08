use crate::domain::models::oidc::id_token_claim::IdTokenClaims;
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use uuid::Uuid;

#[allow(clippy::too_many_arguments)]
pub fn mint_id_token(
    issuer: &str,
    user_id: Uuid,
    client_id: Uuid,
    nonce: Option<String>,
    auth_time: i64,
    refresh_secs: u64,
    jwk_kid: String,
    encoding_key: &EncodingKey,
) -> Result<String, jsonwebtoken::errors::Error> {
    let iat = Utc::now().timestamp() as u64;
    let exp = iat + refresh_secs;

    let claims = IdTokenClaims {
        iss: issuer.to_string(),
        sub: user_id.to_string(),
        aud: client_id.to_string(),
        iat,
        exp,
        nonce,
        auth_time,
    };

    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(jwk_kid);

    encode(&header, &claims, encoding_key)
}
