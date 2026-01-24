mod api;
mod app_config;
mod app_state;
mod domain;
mod infrastructure;

use axum_server::tls_rustls::RustlsConfig;
use deadpool_postgres::{Config, Runtime};
use jsonwebtoken::{DecodingKey, EncodingKey};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, Tokio1Executor};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::task;
use tokio_postgres::NoTls;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    // Install default crypto provider for rustls
    let _ = rustls::crypto::ring::default_provider().install_default();

    let app_cfg = app_config::load_config();
    let mut db_cfg = Config::new();

    println!("private pem path: {}", app_cfg.rsa_private_key_path);
    println!("private pem path: {}", app_cfg.rsa_private_key_path);


    let private_pem = app_cfg.load_rsa_private_pem().unwrap();
    let public_pem = app_cfg.load_rsa_public_pem().unwrap();

    let jwt_encoding_key =
        EncodingKey::from_rsa_pem(private_pem.as_bytes()).expect("Invalid RSA private key PEM");

    let creds = Credentials::new(app_cfg.mail.account.clone(), app_cfg.mail.password.clone());
    let mailer: AsyncSmtpTransport<Tokio1Executor> =
        AsyncSmtpTransport::<Tokio1Executor>::relay(app_cfg.mail.smtp_server.as_str())
            .expect("Failed to connect to smtp server")
            .credentials(creds)
            .build();

    let cors = CorsLayer::new()
        .allow_origin(
            app_cfg
                .frontend_url
                .parse::<axum::http::HeaderValue>()
                .unwrap(),
        )
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
            axum::http::Method::PATCH,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
            axum::http::header::ACCEPT,
        ])
        .allow_credentials(true);

    db_cfg.port = Some(app_cfg.database.port);
    db_cfg.user = Some(app_cfg.database.user.clone());
    db_cfg.password = Some(app_cfg.database.password.clone());
    db_cfg.dbname = Some(app_cfg.database.dbname.clone());
    db_cfg.host = Some(app_cfg.database.host.clone());
    db_cfg.options = Some(app_cfg.database.options.clone());

    let client =
        redis::Client::open(app_cfg.redis.host.clone()).expect("Failed to create Redis client");

    let pool = db_cfg
        .create_pool(Some(Runtime::Tokio1), NoTls)
        .expect("failed to create Postgres pool");

    let state = Arc::new(
        app_state::AppState::new(
            pool,
            mailer,
            app_cfg.clone(),
            client,
            jwt_encoding_key,
            public_pem,
        )
        .await
        .expect("Failed to create AppState"),
    );

    let app = api::routes::create_router(state).layer(cors);

    // let listener = tokio::net::TcpListener::bind(app_cfg.app.host)
    //     .await
    //     .expect("Failed to bind to address");

    let addr = SocketAddr::from((app_cfg.app.addr, app_cfg.app.port));

    let tls_config = RustlsConfig::from_pem_file(
        PathBuf::from(app_cfg.tls.cert_path),
        PathBuf::from(app_cfg.tls.key_path),
    )
    .await
    .expect("Failed to load TLS certificates");

    println!("Server running at https://{}", addr);

    //TODO toto pred odovzdanim odjebat, aj tu webbrowser dependency
    // Open Swagger UI in default browser asynchronously
    task::spawn(async move {
        let url = format!("https://{}/swagger/index.html", addr);
        if webbrowser::open(&url).is_ok() {
            println!("Opened Swagger UI in browser: {}", url);
        } else {
            println!("Failed to open browser. Please visit: {}", url);
        }
    });
    axum_server::bind_rustls(addr, tls_config)
        .serve(app.into_make_service())
        .await
        .expect("Failed to start server");
}
