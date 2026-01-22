use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TempSession {
    pub id: String,
    pub expires_at: i64,
    // TODO Jani pridaj si sem co chces
}


impl TempSession {
    pub fn new(/* nejake parametre */) -> Self {
        TempSession {
            id: "temp_session_id".to_string(),
            expires_at: chrono::Utc::now().timestamp() + 3600, // 1 hour expiry
        }
    }

    
}