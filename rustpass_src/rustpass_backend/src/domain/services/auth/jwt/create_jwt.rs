use crate::domain::enums::roles::UserRole;
use crate::domain::models::claim::Claims;
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use uuid::Uuid;

#[allow(clippy::too_many_arguments)]
pub fn create_jwt(
    secret: &[u8],
    user_id: Uuid,
    sid: &str,
    aud: &str,
    role: UserRole,
    issuer: &str,
    refresh_secs: u64,
    realm_id: i64,
) -> Result<String, jsonwebtoken::errors::Error> {
    let iat = Utc::now().timestamp() as u64;
    let exp = iat + refresh_secs;
    let claims = Claims {
        iss: issuer.to_string(),
        sub: user_id.to_string(),
        aud: aud.to_string(),
        iat,
        exp,
        jti: Uuid::new_v4().to_string(),
        sid: sid.to_string(),
        role,
        realm_id,
    };

    let header = Header::new(Algorithm::HS256);
    encode(&header, &claims, &EncodingKey::from_secret(secret))
}
