mod api;
mod app_state;
mod domain;
mod infrastructure;

use std::env;
use std::net::SocketAddr;
use deadpool_postgres::{Config, Runtime};
use tokio::task;
use tokio_postgres::NoTls;

#[tokio::main]
async fn main() {
    let mut cfg = Config::new();
    // cfg.url = Some(database_url);
    cfg.port = Some(5432);
    cfg.user = Some("postgres".to_string());
    cfg.password = Some("postgres".to_string());
    cfg.dbname = Some("rustpass".to_string());
    cfg.host = Some(env::var("HOST").unwrap_or_else(|_| "localhost".to_string()));
    cfg.options = Some("-c search_path=main,public".to_string());

    let pool = cfg
        .create_pool(Some(Runtime::Tokio1), NoTls)
        .expect("failed to create Postgres pool");

    let state = app_state::AppState { pool };
    let app = api::routes::create_router(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8888")
        .await
        .unwrap();

    let addr = SocketAddr::from(([127, 0, 0, 1], 8888));
    println!("Server running at http://{}", addr);

    // Open Swagger UI in default browser asynchronously
    task::spawn(async move {
        let url = format!("http://{}/swagger", addr);
        if webbrowser::open(&url).is_ok() {
            println!("Opened Swagger UI in browser: {}", url);
        } else {
            println!("Failed to open browser. Please visit: {}", url);
        }
    });

    axum::serve(listener, app).await.unwrap();
}
