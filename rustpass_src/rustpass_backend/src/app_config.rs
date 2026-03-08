use serde::{Deserialize, Serialize};

/// Top–level application configuration loaded from `config.json`.
///
/// Groups together database settings and application/server settings
/// into a single structure that can be deserialized at startup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Configuration for the application's database connection.
    ///
    /// These values are typically used to build a database connection
    /// string or passed directly to the database client.
    pub database: AppDbConfig,
    /// Configuration for the application server itself.
    ///
    /// Controls which address and port the application binds to.
    pub app: AppAppConfig,
    pub mail: MailConfig,

    pub redis: AppRedisConfig,
    pub jwt_secret: String,
    pub jwt_expiry_seconds: u64,
    pub refresh_token_expiry_seconds: u64,
    pub frontend_url: String,

    pub tls: TlsConfig,
    // JWT signing (RS256)
    pub jwt_kid: String,
    pub rsa_private_key_path: String,
    pub rsa_public_key_path: String,
}

impl AppConfig {
    pub fn load_rsa_private_pem(&self) -> std::io::Result<String> {
        std::fs::read_to_string(&self.rsa_private_key_path)
    }

    pub fn load_rsa_public_pem(&self) -> std::io::Result<String> {
        std::fs::read_to_string(&self.rsa_public_key_path)
    }
}

/// Database configuration values.
///
/// All fields are expected to be provided in `config.json` and are used
/// to establish a connection to the backing database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDbConfig {
    /// Database host name or IP address (e.g. `"localhost"` or `"127.0.0.1"`).
    pub host: String,
    /// TCP port number on which the database is listening (typically in `1..=65535`).
    pub port: u16,
    /// User name used for authenticating with the database.
    pub user: String,
    /// Password used for authenticating with the database user.
    ///
    /// This should be treated as sensitive information and not logged.
    pub password: String,
    /// Logical database name to connect to.
    pub dbname: String,
    /// Additional database connection options.
    ///
    /// Typically encoded as a query string fragment or driver-specific
    /// options (e.g. `"sslmode=disable"`). May be empty if no options
    /// are required.
    pub options: String,
}

/// Application/server configuration values.
///
/// Defines how and where the application will be exposed on the network.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppAppConfig {
    /// Host name or interface on which the application should listen
    /// (e.g. `"0.0.0.0"` to listen on all interfaces, or `"127.0.0.1"`
    /// for loopback only).
    pub host: String,
    /// TCP port number the application server should bind to
    /// (must be in the valid port range `1..=65535`).
    pub port: u16,
    /// IPv4 address to bind to, represented as four octets.
    ///
    /// This should correspond to the `host` setting. For example,
    /// `"127.0.0.1"` would be `[127, 0, 0, 1]`.
    pub addr: [u8; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRedisConfig {
    pub host: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailConfig {
    pub smtp_server: String,
    pub account: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    pub cert_path: String,
    pub key_path: String,
}

pub fn load_config() -> AppConfig {
    let contents = std::fs::read_to_string("config.json")
        .expect("config.json not found, read README.md for more information");
    serde_json::from_str(&contents)
        .expect("niekto to dojebal v config.json, read README.md for more information")
}
