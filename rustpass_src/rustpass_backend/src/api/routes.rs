use crate::api::api_doc::ApiDoc;
use crate::api::errors::api_error::ApiError;
use crate::api::handlers::auth::login_handler::login_handler;
use crate::api::handlers::auth::refresh_handler::refresh_handler;
use crate::api::handlers::group::create_group_handler::create_group_handler;
use crate::api::handlers::group::delete_group_handler::delete_group_handler;
use crate::api::handlers::group::get_group_by_id_handler::get_group_by_id_handler;
use crate::api::handlers::group::get_groups_by_realm_handler::get_groups_by_realm_handler;
use crate::api::handlers::group::update_group_handler::update_group_handler;
use crate::api::handlers::permission::create_permission_handler::create_permission_handler;
use crate::api::handlers::permission::delete_permission_handler::delete_permission_handler;
use crate::api::handlers::permission::get_permission_by_id_handler::get_permission_by_id_handler;
use crate::api::handlers::permission::get_permissions_by_realm_handler::get_permissions_by_realm_handler;
use crate::api::handlers::permission::update_permission_handler::update_permission_handler;
use crate::api::handlers::realm::create_realm_handler::create_realm_handler;
use crate::api::handlers::realm::delete_realm_handler::delete_realm_handler;
use crate::api::handlers::realm::get_all_realms_handler::get_all_realms_handler;
use crate::api::handlers::realm::get_realm_by_id_handler::get_realm_by_id_handler;
use crate::api::handlers::realm::update_realm_handler::update_realm_handler;
use crate::api::handlers::user::create_user_handler::create_user_handler;
use crate::api::handlers::user::delete_user_handler::delete_user_handler;
use crate::api::handlers::user::get_invite_details_handler::get_invite_details_handler;
use crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler;
use crate::api::handlers::user::get_users_by_realm_handler::get_users_by_realm_handler;
use crate::api::handlers::user::invite_user_handler::invite_user_handler;
use crate::api::handlers::user::register_user_handler::register_user_handler;
use crate::api::handlers::user::update_user_handler::update_user_handler;
use crate::app_state::AppState;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use crate::domain::services::mail::send_invite_mail;
use crate::infrastructure::dtos::send_email_dto::SendEmailDto;
use axum::extract::State;
use axum::middleware::from_extractor_with_state;
use axum::routing::{delete, post, put};
use axum::{Json, Router, routing::get};
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub fn create_router(app_state: Arc<AppState>) -> Router {
    // clone the state for the middleware because with_state will move the original
    let middleware_state = app_state.clone();

    let permission_routes = Router::new()
        .route("/{permission_id}", get(get_permission_by_id_handler))
        .route("/realm/{realm_id}", get(get_permissions_by_realm_handler))
        .route("/create", post(create_permission_handler))
        .route("/{permission_id}", put(update_permission_handler))
        .route("/{permission_id}", delete(delete_permission_handler))
        .layer(
            from_extractor_with_state::<AuthenticatedUser, Arc<AppState>>(middleware_state.clone()),
        );

    let authenticated_user_routes = Router::new()
        .route("/{user_id}", get(get_user_by_id_handler))
        .route("/realm/{realm_id}", get(get_users_by_realm_handler))
        .route("/create", post(create_user_handler))
        .route("/{user_id}", put(update_user_handler))
        .route("/{user_id}", delete(delete_user_handler))
        .route("/invite", post(invite_user_handler))
        .layer(
            from_extractor_with_state::<AuthenticatedUser, Arc<AppState>>(middleware_state.clone()),
        );

    let realm_routes = Router::new()
        .route("/{realm_id}", get(get_realm_by_id_handler))
        .route("/create", post(create_realm_handler))
        .route("/{realm_id}", delete(delete_realm_handler))
        .route("/{realm_id}", put(update_realm_handler))
        .route("/all", get(get_all_realms_handler))
        .layer(
            from_extractor_with_state::<AuthenticatedUser, Arc<AppState>>(middleware_state.clone()),
        );

    let group_routes = Router::new()
        .route("/{group_id}", get(get_group_by_id_handler))
        .route("/realm/{realm_id}", get(get_groups_by_realm_handler))
        .route("/create", post(create_group_handler))
        .route("/{group_id}", put(update_group_handler))
        .route("/{group_id}", delete(delete_group_handler))
        .layer(
            from_extractor_with_state::<AuthenticatedUser, Arc<AppState>>(middleware_state.clone()),
        );

    let auth = Router::new()
        .route("/login", post(login_handler))
        .route("/refresh", post(refresh_handler));

    Router::new()
        .route("/hello", get(hello_handler))
        .route("/send-mail", post(mail_handler))
        .nest("/permission", permission_routes)
        .nest("/user", authenticated_user_routes)
        .route("/user/invite/{token}", get(get_invite_details_handler))
        .route("/user/register", post(register_user_handler))
        .nest("/realm", realm_routes)
        .nest("/auth", auth)
        .nest("/group", group_routes)
        .with_state(app_state.clone())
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
async fn mail_handler(
    State(state): State<Arc<AppState>>,
    Json(body): Json<SendEmailDto>,
) -> Result<(), ApiError> {
    send_invite_mail::send_invite_mail(state.as_ref(), &body.to, &body.token).await
}
