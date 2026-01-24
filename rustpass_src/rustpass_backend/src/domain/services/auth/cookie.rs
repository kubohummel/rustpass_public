use cookie::Cookie;
use uuid::Uuid;

pub fn create_session_cookie(session_id: Uuid) -> Cookie<'static> {
    Cookie::build(("SSO_SESSION", session_id.to_string()))
        .path("/")
        .http_only(true)
        .secure(false) // Set to true in production with HTTPS
        .same_site(cookie::SameSite::Lax)
        .max_age(cookie::time::Duration::hours(24))
        .build()
}
