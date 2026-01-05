use axum::{Router, routing::get};

pub fn create_router() -> Router {
    Router::new().route("/hello", get(hello_handler))
}

async fn hello_handler() -> &'static str {
    "Hello world"
}
