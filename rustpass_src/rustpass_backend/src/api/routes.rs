use crate::api::handlers::permission::create_permission_handler::create_permission_handler;
use crate::api::handlers::permission::delete_permission_handler::delete_permission_handler;
use crate::api::handlers::permission::get_permission_by_id_handler::get_permission_by_id_handler;
use crate::api::handlers::permission::get_permissions_by_realm_handler::get_permissions_by_realm_handler;
use crate::api::handlers::permission::update_permission_handler::update_permission_handler;
use crate::api::handlers::user::create_user_handler::create_user_handler;
use crate::api::handlers::user::delete_user_handler::delete_user_handler;
use crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler;
use crate::api::handlers::user::get_users_by_realm_handler::get_users_by_realm_handler;
use crate::api::handlers::user::update_user_handler::update_user_handler;
use crate::app_state::AppState;
use axum::routing::{Route, delete, post, put};
use axum::{Router, routing::get};

pub fn create_router(app_state: AppState) -> Router {
    let permission_routes = Router::new()
        .route("/{permission_id}", get(get_permission_by_id_handler))
        .route("/realm/{realm_id}", get(get_permissions_by_realm_handler))
        .route("/create", post(create_permission_handler))
        .route("/{permission_id}", put(update_permission_handler))
        .route("/{permission_id}", delete(delete_permission_handler));

    let user_routes = Router::new()
        .route("/{user_id}", get(get_user_by_id_handler))
        .route("/realm/{realm_id}", get(get_users_by_realm_handler))
        .route("/create", post(create_user_handler))
        .route("/{user_id}", put(update_user_handler))
        .route("/{user_id}", delete(delete_user_handler));

    Router::new()
        .route("/hello", get(hello_handler))
        .nest("/user", user_routes)
        .nest("/permission", permission_routes)
        .with_state(app_state)
}

async fn hello_handler() -> &'static str {
    "Hello world"
}
