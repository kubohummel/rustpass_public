use crate::api::handlers::user::create_user_handler::create_user_handler;
use crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler;
use crate::app_state::AppState;
use axum::routing::post;
use axum::{Router, routing::get};
use crate::api::handlers::permission::get_permission_by_id_handler::get_permission_by_id_handler;

pub fn create_router(app_state: AppState) -> Router {
    Router::new()
        .route("/hello", get(hello_handler))
        .route("/user/get/{user_id}", get(get_user_by_id_handler))
        .route("/user/create", post(create_user_handler))
        .route("/permission/get/{permission_id}", get(get_permission_by_id_handler))
        .with_state(app_state)
}

async fn hello_handler() -> &'static str {
    "Hello world"
}
