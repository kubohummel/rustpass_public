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

pub fn load_config() -> Result<AppConfig, String> {
    let contents = std::fs::read_to_string("config.json")
        .map_err(|e| format!("Failed to read config.json: {}. Read README.md for more information.", e))?;

    let config: AppConfig = serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse config.json: {}. Read README.md for more information.", e))?;

    Ok(config)
}
