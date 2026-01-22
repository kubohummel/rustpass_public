use uuid::Uuid;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct ClientSession {
    pub session_id: String,
    pub user_id: String,
    pub expires_at: i64,
    pub auth_time: i64,
    pub current_services: Vec<Uuid>,
}

impl ClientSession {
    pub fn new(
        session_id: String,
        user_id: String,
        expires_at: i64,
        auth_time: i64,
        current_services: Vec<Uuid>,
    ) -> Self {
        ClientSession {
            session_id,
            user_id,
            expires_at,
            auth_time,
            current_services,
        }
    }
}
