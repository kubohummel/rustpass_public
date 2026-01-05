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
    let database_url = env::var("postgresql://postgres:postgres@postgres:5432/rustpass").expect(
        "DATABASE_URL env var is required (e.g. postgres://user:pass@localhost:5432/dbname)",
    );

    let mut cfg = Config::new();
    cfg.url = Some(database_url);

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
