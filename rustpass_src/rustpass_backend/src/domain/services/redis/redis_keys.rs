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

pub fn mfa_code_key(user_id: i64) -> String {
    format!("MfaService:mfa_code:{}", user_id)
}
