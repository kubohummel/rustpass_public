use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub database: AppDbConfig,
    pub app: AppAppConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDbConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub dbname: String,
    pub options: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppAppConfig {
    pub host: String,
    pub port: u16,
    pub addr: [u8; 4],
}

pub fn load_config() -> AppConfig {
    let contents = std::fs::read_to_string("config.json")
        .expect("config.json not found, read README.md for more information");
    serde_json::from_str(&contents)
        .expect("niekto to dojebal v config.json, read README.md for more information")
}
