mod api;
mod app_state;
mod infrastructure;
mod domain;

use std::env;

use deadpool_postgres::{Config, Runtime};
use tokio_postgres::NoTls;

#[tokio::main]
async fn main() {
    // Expect e.g. "postgres://user:pass@localhost:5432/dbname"
    let database_url = "jdbc:postgresql://localhost:5432/rustpass".to_string();


    let mut cfg = Config::new();
    // cfg.url = Some(database_url);
    cfg.port = Some(5432);
    cfg.user = Some("postgres".to_string());
    cfg.password = Some("postgres".to_string());
    cfg.dbname = Some("rustpass".to_string());
    cfg.host = Some(env::var("HOST").unwrap_or_else(|_| "localhost".to_string()));

    let pool = cfg
        .create_pool(Some(Runtime::Tokio1), NoTls)
        .expect("failed to create Postgres pool");

    let state = app_state::AppState { pool };
    let app = api::routes::create_router(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8888")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:8888");

    axum::serve(listener, app).await.unwrap();
}
