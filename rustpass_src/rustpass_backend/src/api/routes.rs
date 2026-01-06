use crate::api::handlers::user::create_user_handler::create_user_handler;
use crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler;
use crate::app_state::AppState;
use axum::routing::post;
use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use crate::api::docs::user_doc::UserDoc;

pub fn create_router(app_state: AppState) -> Router {
    Router::new()
        .route("/hello", get(hello_handler))
        .route("/user/get/{user_id}", get(get_user_by_id_handler))
        .route("/user/create", post(create_user_handler))
        .with_state(app_state)
        .merge(SwaggerUi::new("/swagger").url("/api-docs/openapi.json", UserDoc::openapi()))
}

async fn hello_handler() -> &'static str {
    "Hello world"
}
