mod api;

#[tokio::main]
async fn main() {
    let app = api::routes::create_router();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8888")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:8888");

    axum::serve(listener, app).await.unwrap();
}
