use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    SystemAdmin = 1,
    Admin = 2,
    User = 3,
}
