use crate::app_config::AppConfig;
use crate::domain::models::client::Client;
use crate::infrastructure::repositories::client::{
    get_all_clients, get_client_with_redirect_and_origin_uris,
};
use dashmap::DashMap;
use deadpool_postgres::Pool;
use jsonwebtoken::EncodingKey;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct AppState {
    pub pool: Pool,
    pub mailer: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
    pub cfg: AppConfig,
    pub redis_client: redis::Client,
    pub client_cache: DashMap<Uuid, Client>,
    pub jwt_encoding_key: EncodingKey,
    pub rsa_public_key_pem: String,
}

impl AppState {
    pub async fn new(
        pool: Pool,
        mailer: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
        cfg: AppConfig,
        redis_client: redis::Client,
        jwt_encoding_key: EncodingKey,
        rsa_public_key_pem: String,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut conn = pool.get().await?;

        let clients_api = get_all_clients(&mut conn).await?;

        let mut clients = Vec::new();

        for client in clients_api {
            let client_with_urls =
                get_client_with_redirect_and_origin_uris(client.id, &mut conn).await?;
            if let Some(c) = client_with_urls {
                clients.push((client.id, c));
            }
        }

        let clients: DashMap<Uuid, Client> = DashMap::from_iter(clients.into_iter());

        Ok(AppState {
            pool,
            mailer,
            cfg,
            redis_client,
            client_cache: clients,
            jwt_encoding_key,
            rsa_public_key_pem,
        })
    }
}
