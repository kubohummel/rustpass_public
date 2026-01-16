use uuid::Uuid;

pub fn invite_key(code: &Uuid) -> String {
    format!("InviteService:invite_token:{}", code)
}

pub fn session_key(session_id: &Uuid) -> String {
    format!("SessionService:session_id:{}", session_id)
}

pub fn refresh_token_key(token: &str) -> String {
    format!("RefreshTokenService:refresh_token:{}", token)
}

