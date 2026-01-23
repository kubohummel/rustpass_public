use crate::app_config::AppConfig;
use crate::domain::models::client::Client;
use crate::infrastructure::repositories::client::get_all_clients;
use dashmap::DashMap;
use deadpool_postgres::Pool;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct AppState {
    pub pool: Pool,
    pub mailer: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
    pub cfg: AppConfig,
    pub redis_client: redis::Client,
    pub client_cache: DashMap<Uuid, Client>,
}

impl AppState {
    pub async fn new(
        pool: Pool,
        mailer: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
        cfg: AppConfig,
        redis_client: redis::Client,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut conn = pool.get().await?;

        let clients = get_all_clients(&mut conn).await?;

        let clients: DashMap<Uuid, Client> = clients
            .into_iter()
            .map(|client| (client.id, client))
            .collect();

        Ok(AppState {
            pool,
            mailer,
            cfg,
            redis_client,
            client_cache: clients,
        })
    }
}
