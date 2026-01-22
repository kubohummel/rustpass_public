use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TempSession {
    pub id: Uuid,
    pub expires_at: u64,
    // TODO Jani pridaj si sem co chces
}

impl TempSession {
    pub fn new(/* nejake parametre */) -> Self {
        TempSession {
            id: Uuid::new_v4(),
            expires_at: 3600, // 1 hour expiry
        }
    }
}
