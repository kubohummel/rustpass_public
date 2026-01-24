use cookie::Cookie;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    app_state::AppState, domain::errors::oidc_error::OidcError,
    infrastructure::redis::delete_client_session::delete_client_session,
};

pub async fn oidc_logout(
    state: Arc<AppState>,
    session_id: Option<Uuid>,
    post_logout_redirect_uri: Option<String>,
) -> Result<(Option<String>, Cookie<'static>), OidcError> {
    // Delete the session from Redis if it exists
    if let Some(sid) = session_id {
        // Delete the client session using the proper infrastructure function
        let _ = delete_client_session(&state.redis_client, sid).await?;
    }

    // Create an expired cookie to clear it from the browser
    let clear_cookie = Cookie::build(("SSO_SESSION", ""))
        .path("/")
        .http_only(true)
        .secure(false) // Set to true in production with HTTPS
        .same_site(cookie::SameSite::Lax)
        .max_age(cookie::time::Duration::seconds(0)) // Expire immediately
        .build();

    Ok((post_logout_redirect_uri, clear_cookie))
}
