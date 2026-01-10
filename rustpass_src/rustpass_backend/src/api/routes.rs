use crate::api::docs::api_doc::ApiDoc;
use crate::api::handlers::realm::create_realm_handler::create_realm_handler;
use crate::api::handlers::realm::delete_realm_handler::delete_realm_handler;
use crate::api::handlers::realm::get_realm_by_id_handler::get_realm_by_id_handler;
use crate::api::handlers::realm::update_realm_handler::update_realm_handler;
use crate::api::handlers::user::create_user_handler::create_user_handler;
use crate::api::handlers::user::delete_user_handler::delete_user_handler;
use crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler;
use crate::api::handlers::user::get_users_by_realm_handler::get_users_by_realm_handler;
use crate::api::handlers::user::update_user_handler::update_user_handler;
use crate::app_state::AppState;
use crate::infrastructure::dtos::send_email_dto::SendEmailDto;
use crate::services::mail_service::send_token_email;
use axum::extract::State;
use axum::routing::{delete, post, put};
use axum::{Json, Router, routing::get};
use lettre::{AsyncTransport, Message};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub fn create_router(app_state: AppState) -> Router {
    let user_routes = Router::new()
        .route("/{user_id}", get(get_user_by_id_handler))
        .route("/realm/{realm_id}", get(get_users_by_realm_handler))
        .route("/create", post(create_user_handler))
        .route("/{user_id}", put(update_user_handler))
        .route("/{user_id}", delete(delete_user_handler));

    let realm_routes = Router::new()
        .route("/{realm_id}", get(get_realm_by_id_handler))
        .route("/create", post(create_realm_handler))
        .route("/{realm_id}", delete(delete_realm_handler))
        .route("/{realm_id}", put(update_realm_handler));

    Router::new()
        .route("/hello", get(hello_handler))
        .route("/send-mail", post(mail_handler))
        .nest("/user", user_routes)
        .nest("/realm", realm_routes)
        .with_state(app_state)
        .merge(
            SwaggerUi::new("/swagger/index.html").url("/swagger/swagger.json", ApiDoc::openapi()),
        )
}

#[utoipa::path(
    get,
    path = "/hello",
    responses(
        (status = 200, description = "Hello world response", body = String)
    ),
    tag = "hello"
)]
async fn hello_handler() -> &'static str {
    "Hello world"
}

#[utoipa::path(
    post,
    path = "/send-mail",
    request_body = SendEmailDto,
    responses(
        (status = 200, description = "Sends a simple email", body = String)
    ),
    tag = "hello"
)]
async fn mail_handler(State(state): State<AppState>, Json(body): Json<SendEmailDto>) {
    send_token_email(state, &body.to, &body.token)
        .await
        .unwrap();
}
