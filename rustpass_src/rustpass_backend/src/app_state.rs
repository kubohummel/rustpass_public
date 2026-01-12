use crate::app_config::AppConfig;
use deadpool_postgres::Pool;

#[derive(Clone, Debug)]
pub struct AppState {
    pub pool: Pool,
    pub mailer: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
    pub cfg: AppConfig,
    pub redis_client: redis::Client,
}
