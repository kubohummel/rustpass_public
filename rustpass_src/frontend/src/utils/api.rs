use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::wasm_bindgen;

use crate::models::admin::AdminRole;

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

// Backend API URL - uses /api prefix which nginx proxies to backend
// This avoids CORS and certificate issues
// For direct backend access (development), use "https://localhost:8888"
const API_BASE_URL: &str = "/api";

fn get_url(path: &str) -> String {
    format!("{}{}", API_BASE_URL, path)
}
async fn refresh_token() -> Result<String, String> {
    let refresh_token = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("refresh_token").ok().flatten())
        .ok_or_else(|| "No refresh token found".to_string())?;

    let response = Request::post(&get_url("/auth/refresh"))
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

pub fn get_token() -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("auth_token").ok().flatten())
        .unwrap_or_default()
}

pub async fn api_get(path: &str) -> Result<gloo_net::http::Response, String> {
    let url = get_url(path);
    let token = get_token();

    let response = Request::get(&url)
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::get(&url)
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
    path: &str,
    body: &impl Serialize,
) -> Result<gloo_net::http::Response, String> {
    let url = get_url(path);
    let token = get_token();

    let response = Request::post(&url)
        .header("Authorization", &format!("Bearer {}", token))
        .json(body)
        .map_err(|_| "Failed to create request".to_string())?
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::post(&url)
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
pub async fn api_put(
    path: &str,
    body: &impl Serialize,
) -> Result<gloo_net::http::Response, String> {
    let url = get_url(path);
    let token = get_token();

    let response = Request::put(&url)
        .header("Authorization", &format!("Bearer {}", token))
        .json(body)
        .map_err(|_| "Failed to create request".to_string())?
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::put(&url)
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
pub async fn api_delete(path: &str) -> Result<gloo_net::http::Response, String> {
    let url = get_url(path);
    let token = get_token();

    let response = Request::delete(&url)
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    // If 401, try to refresh token and retry
    if response.status() == 401 {
        let new_token = refresh_token().await?;

        let retry_response = Request::delete(&url)
            .header("Authorization", &format!("Bearer {}", new_token))
            .send()
            .await
            .map_err(|_| "Failed to send retry request".to_string())?;

        return Ok(retry_response);
    }

    Ok(response)
}

pub async fn public_api_get(path: &str) -> Result<gloo_net::http::Response, String> {
    Request::get(&get_url(path))
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())
}

pub async fn public_api_post(
    path: &str,
    body: &impl Serialize,
) -> Result<gloo_net::http::Response, String> {
    Request::post(&get_url(path))
        .json(body)
        .map_err(|_| "Failed to create request".to_string())?
        .send()
        .await
        .map_err(|_| "Failed to send request".to_string())
}

pub async fn public_api_post_with_credentials(
    path: &str,
    body: &impl Serialize,
) -> Result<gloo_net::http::Response, String> {
    let body_json =
        serde_json::to_string(body).map_err(|_| "Failed to serialize body".to_string())?;

    let mut opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_credentials(web_sys::RequestCredentials::Include);
    opts.set_body(&wasm_bindgen::JsValue::from_str(&body_json));

    let request = web_sys::Request::new_with_str_and_init(&get_url(path), &opts)
        .map_err(|_| "Failed to create request".to_string())?;

    request
        .headers()
        .set("Content-Type", "application/json")
        .map_err(|_| "Failed to set content-type header".to_string())?;

    let window = web_sys::window().ok_or("No window object")?;
    let resp_value = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|_| "Failed to send request".to_string())?;

    let resp: web_sys::Response = resp_value
        .dyn_into()
        .map_err(|_| "Failed to convert response".to_string())?;

    Ok(gloo_net::http::Response::from(resp))
}

// Helper types and function for decoding JWT claims from the auth token.

#[derive(Deserialize)]
pub struct JwtPayload {
    pub sub: Uuid,
    pub realm_id: Uuid,
    pub role: AdminRole,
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
