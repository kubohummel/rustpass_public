use crate::domain::errors::oidc_error::OidcError;
use jsonwebtoken::jwk::{
    AlgorithmParameters, CommonParameters, Jwk, KeyAlgorithm, KeyOperations, PublicKeyUse,
    RSAKeyParameters, RSAKeyType,
};
use pkcs8::DecodePublicKey;
use rsa::RsaPublicKey;
use rsa::traits::PublicKeyParts;

pub fn rsa_pem_to_jwk(kid: &str, public_pem: &str) -> Result<Jwk, OidcError> {
    let pub_key =
        RsaPublicKey::from_public_key_pem(public_pem).map_err(|_| OidcError::ServerError)?;

    let n_bytes = pub_key.n().to_string();
    let e_bytes = pub_key.e().to_string();

    Ok(Jwk {
        common: CommonParameters {
            public_key_use: Some(PublicKeyUse::Signature), // "sig"
            key_operations: Some(vec![KeyOperations::Verify]),
            key_algorithm: Some(KeyAlgorithm::RS256),
            key_id: Some(kid.to_string()),
            ..Default::default()
        },
        algorithm: AlgorithmParameters::RSA(RSAKeyParameters {
            key_type: RSAKeyType::RSA,
            n: n_bytes,
            e: e_bytes,
            ..Default::default()
        }),
    })
}
