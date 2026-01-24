use crate::api::models::protocol::token_request::TokenRequest;
use crate::api::models::protocol::token_response::TokenResponse;
use crate::app_state::AppState;
use crate::domain::errors::oidc_error::OidcError;
use crate::domain::services::auth::oidc::issuer::issuer;
use crate::domain::services::auth::oidc::mint_access_token::mint_access_token;
use crate::domain::services::auth::oidc::mint_id_token::mint_id_token;
use crate::domain::services::auth::oidc::pkce::verify_pkce::verify_pkce_s256;
use crate::infrastructure::redis::consume_auth_code_meta_data::consume_auth_code_meta_data;
use axum::Json;
use std::sync::Arc;
use uuid::Uuid;

pub async fn oidc_token(
    state: Arc<AppState>,
    req: TokenRequest,
    realm_id: Uuid,
) -> Result<Json<TokenResponse>, OidcError> {
    if req.grant_type != "authorization_code" {
        return Err(OidcError::UnsupportedGrantType);
    }

    let code_data = consume_auth_code_meta_data(&state.redis_client, &req.code)
        .await
        .map_err(|_| OidcError::ServerError)?;
    let code_data = code_data.ok_or(OidcError::InvalidGrant)?;

    if req.client_id != code_data.client_id {
        return Err(OidcError::InvalidGrant);
    }

    if req.redirect_uri != code_data.redirect_uri {
        return Err(OidcError::InvalidGrant);
    }

    if let Some(pkce) = code_data.pkce {
        let verifier = req.code_verifier.ok_or(OidcError::InvalidGrant)?;
        verify_pkce_s256(verifier, &pkce.code_challenge)?;
    }

    let iss = issuer(&state, realm_id);
    let access_aud = code_data.client_id.clone(); // simple for now
    let scope_str = code_data.scopes.join(" ");
    dbg!("pibus");
    let access = mint_access_token(
        &iss,
        code_data.user_id,
        access_aud,
        code_data.client_id,
        &scope_str,
        &state.cfg.jwt_secret.as_bytes(),
        state.cfg.jwt_expiry_seconds,
        state.cfg.jwt_kid.clone(),
        &state.jwt_encoding_key,
    )?;
    dbg!("pibus123345");
    let id = mint_id_token(
        &iss,
        code_data.user_id,
        code_data.client_id,
        code_data.nonce,
        code_data.auth_time,
        &state.cfg.jwt_secret.as_bytes(),
        state.cfg.jwt_expiry_seconds,
        state.cfg.jwt_kid.clone(),
        &state.jwt_encoding_key,
    )?;

    Ok(Json(TokenResponse {
        access_token: access,
        id_token: id,
        token_type: "Bearer".to_string(),
        expires_in: state.cfg.jwt_expiry_seconds,
        refresh_token: None,
    }))
}
