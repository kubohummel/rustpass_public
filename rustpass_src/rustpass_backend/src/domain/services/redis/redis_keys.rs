use uuid::Uuid;

pub fn invite_key(code: &Uuid) -> String {
    format!("UserInviteService:invite_token:{}", code)
}

pub fn session_key(session_id: &Uuid) -> String {
    format!("SessionService:session_id:{}", session_id)
}

pub fn user_sessions_key(user_id: &Uuid) -> String {
    format!("UserService:user_sessions:{}", user_id)
}

pub fn refresh_token_key(token: &str) -> String {
    format!("RefreshTokenService:refresh_token:{}", token)
}

pub fn mfa_session_key(session_token: &str) -> String {
    format!("MfaService:session:{}", session_token)
}

pub fn mfa_attempts_key(session_token: &str) -> String {
    format!("MfaService:attempts:{}", session_token)
}
