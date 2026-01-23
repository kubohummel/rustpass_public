use cookie::Cookie;
use uuid::Uuid;

pub fn create_session_cookie(session_id: Uuid) -> Cookie<'static> {
    Cookie::build(("session_id", session_id.to_string()))
        .path("/auth")
        .domain("127.0.0.1:8888") // replace with your domain
        .http_only(true)
        .secure(true) // this is also set in the next line implicitly
        .same_site(cookie::SameSite::None)
        .max_age(cookie::time::Duration::hours(1))
        .build()
}
