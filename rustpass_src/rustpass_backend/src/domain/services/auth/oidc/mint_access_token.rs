use crate::domain::models::oidc::access_token_claim::AccessTokenClaims;
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use uuid::Uuid;

pub fn mint_access_token(
    issuer: &str,
    user_id: Uuid,
    audience: Uuid,
    client_id: Uuid,
    scope: &str,
    secret: &[u8],
    refresh_secs: u64,
    jwk_kid: String,
    private_pem: String,
) -> Result<String, jsonwebtoken::errors::Error> {
    let iat = Utc::now().timestamp() as u64;
    let exp = iat + refresh_secs;

    let claims = AccessTokenClaims {
        iss: issuer.to_string(),
        sub: user_id.to_string(),
        aud: audience.to_string(),
        iat,
        exp,
        jti: Uuid::new_v4().to_string(),
        scope: scope.to_string(),
        client_id: client_id.to_string(),
    };

    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(jwk_kid);

    encode(
        &header,
        &claims,
        &EncodingKey::from_rsa_pem(private_pem.as_bytes())?,
    )
}
