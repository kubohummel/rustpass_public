use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::pages::users::UserRole;

#[allow(dead_code)]
#[derive(Serialize)]
struct RefreshRequest {
    refresh_token: String,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct AuthResult {
    token: String,
    refresh_token: String,
}

async fn refresh_token() -> Result<String, String> {
    let refresh_token = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("refresh_token").ok().flatten())
        .ok_or_else(|| "No refresh token found".to_string())?;

    let response = Request::post("http://127.0.0.1:8888/auth/refresh")
        .json(&RefreshRequest { refresh_token })
        .map_err(|_| "Failed to create request".to_string())?
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    if !response.ok() {
        return Err("Failed to refresh token".to_string());
    }

    let auth_result = response
        .json::<AuthResult>()
        .await
        .map_err(|_| "Failed to parse response".to_string())?;

    // Store new tokens
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("auth_token", &auth_result.token);
        let _ = storage.set_item("refresh_token", &auth_result.refresh_token);
    }

    Ok(auth_result.token)
}

pub async fn api_get(url: &str) -> Result<gloo_net::http::Response, String> {
    let token = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten())
        .unwrap_or_default();

    let response = Request::get(url)
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::get(url)
            .header("Authorization", &format!("Bearer {}", new_token))
            .send()
            .await
            .map_err(|_| "Failed to send retry request".to_string())?;

        return Ok(retry_response);
    }

    Ok(response)
}

#[allow(dead_code)]
pub async fn api_post(
    url: &str,
    body: &impl Serialize,
) -> Result<gloo_net::http::Response, String> {
    let token = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten())
        .unwrap_or_default();

    let response = Request::post(url)
        .header("Authorization", &format!("Bearer {}", token))
        .json(body)
        .map_err(|_| "Failed to create request".to_string())?
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::post(url)
            .header("Authorization", &format!("Bearer {}", new_token))
            .json(body)
            .map_err(|_| "Failed to create retry request".to_string())?
            .send()
            .await
            .map_err(|_| "Failed to send retry request".to_string())?;

        return Ok(retry_response);
    }

    Ok(response)
}

#[allow(dead_code)]
pub async fn api_put(url: &str, body: &impl Serialize) -> Result<gloo_net::http::Response, String> {
    let token = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten())
        .unwrap_or_default();

    let response = Request::put(url)
        .header("Authorization", &format!("Bearer {}", token))
        .json(body)
        .map_err(|_| "Failed to create request".to_string())?
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::put(url)
            .header("Authorization", &format!("Bearer {}", new_token))
            .json(body)
            .map_err(|_| "Failed to create retry request".to_string())?
            .send()
            .await
            .map_err(|_| "Failed to send retry request".to_string())?;

        return Ok(retry_response);
    }

    Ok(response)
}

#[allow(dead_code)]
pub async fn api_delete(url: &str) -> Result<gloo_net::http::Response, String> {
    let token = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten())
        .unwrap_or_default();

    let response = Request::delete(url)
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::delete(url)
            .header("Authorization", &format!("Bearer {}", new_token))
            .send()
            .await
            .map_err(|_| "Failed to send retry request".to_string())?;

        return Ok(retry_response);
    }

    Ok(response)
}


// Helper types and function for decoding JWT claims from the auth token.

#[derive(Deserialize)]
pub struct JwtPayload {
    pub sub: Uuid,
    pub realm_id: Uuid,
    pub role: UserRole,
}

pub fn get_claims_from_token(token: &str) -> Option<JwtPayload> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }

    if let Ok(decoded_vec) = URL_SAFE_NO_PAD.decode(parts[1]) {
        return serde_json::from_slice(&decoded_vec).ok();
    }
    None
}
