use crate::api::api_doc::ApiDoc;
use crate::api::handlers::admin::delete_admin_handler::delete_admin_handler;
use crate::api::handlers::admin::get_admin_by_id_handler::get_admin_by_id_handler;
use crate::api::handlers::admin::get_admin_invite_details_handler::get_admin_invite_details_handler;
use crate::api::handlers::admin::get_admins_by_realm_handler::get_admins_by_realm_handler;
use crate::api::handlers::admin::invite_admin_handler::invite_admin_handler;
use crate::api::handlers::admin::update_admin_handler::update_admin_handler;
use crate::api::handlers::auth::identity_handler::identity_handler;
use crate::api::handlers::auth::login_handler::login_handler;
use crate::api::handlers::auth::logout_handler::logout_admin_handler;
use crate::api::handlers::auth::refresh_handler::refresh_handler;
use crate::api::handlers::auth::register_admin_handler::register_admin_handler;
use crate::api::handlers::auth::verify_mfa_handler::verify_mfa_handler;
use crate::api::handlers::auth::request_password_reset_handler::request_password_reset_handler;
use crate::api::handlers::auth::reset_password_handler::reset_password_handler;
use crate::api::handlers::client::create_client_handler::create_client_handler;
use crate::api::handlers::client::delete_client_handler::delete_client_handler;
use crate::api::handlers::client::get_client_by_id_handler::get_client_by_id_handler;
use crate::api::handlers::client::get_clients_by_realm_handler::get_clients_by_realm_handler;
use crate::api::handlers::client::update_client_handler::update_client_handler;
use crate::api::handlers::group::create_group_handler::create_group_handler;
use crate::api::handlers::group::delete_group_handler::delete_group_handler;
use crate::api::handlers::group::get_group_by_id_handler::get_group_by_id_handler;
use crate::api::handlers::group::get_groups_by_realm_handler::get_groups_by_realm_handler;
use crate::api::handlers::group::update_group_handler::update_group_handler;
use crate::api::handlers::origin_url::create_origin_url_handler::create_origin_url_handler;
use crate::api::handlers::origin_url::delete_origin_url_handler::delete_origin_url_handler;
use crate::api::handlers::origin_url::get_origin_urls_by_client_handler::get_origin_urls_by_client_handler;
use crate::api::handlers::permission::assign_user_permission_handler::assign_user_permission_handler;
use crate::api::handlers::permission::create_permission_handler::create_permission_handler;
use crate::api::handlers::permission::delete_permission_handler::delete_permission_handler;
use crate::api::handlers::permission::get_permission_by_id_handler::get_permission_by_id_handler;
use crate::api::handlers::permission::get_permissions_by_client_handler::get_permissions_by_client_handler;
use crate::api::handlers::permission::get_permissions_by_realm_handler::get_permissions_by_realm_handler;
use crate::api::handlers::permission::get_user_permissions_handler::get_user_permissions_handler;
use crate::api::handlers::permission::remove_user_permission_handler::remove_user_permission_handler;
use crate::api::handlers::permission::update_permission_handler::update_permission_handler;
use crate::api::handlers::protocol::oidc_auth_handler::oidc_auth_handler;
use crate::api::handlers::protocol::oidc_certs_handler::oidc_certs_handler;
use crate::api::handlers::protocol::oidc_login_handler::oidc_login_handler;
use crate::api::handlers::protocol::oidc_logout_handler::oidc_logout_handler;
use crate::api::handlers::protocol::oidc_mfa_verify_handler::oidc_mfa_verify_handler;
use crate::api::handlers::protocol::oidc_token_handler::oidc_token_handler;
use crate::api::handlers::realm::create_realm_handler::create_realm_handler;
use crate::api::handlers::realm::delete_realm_handler::delete_realm_handler;
use crate::api::handlers::realm::get_all_realms_handler::get_all_realms_handler;
use crate::api::handlers::realm::get_realm_by_id_handler::get_realm_by_id_handler;
use crate::api::handlers::realm::update_realm_handler::update_realm_handler;
use crate::api::handlers::redirect_url::create_redirect_url_handler::create_redirect_url_handler;
use crate::api::handlers::redirect_url::delete_redirect_url_handler::delete_redirect_url_handler;
use crate::api::handlers::redirect_url::get_redirect_urls_by_client_handler::get_redirect_urls_by_client_handler;
use crate::api::handlers::user::delete_user_handler::delete_user_handler;
use crate::api::handlers::user::get_user_available_permissions_handler::get_user_available_permissions_handler;
use crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler;
use crate::api::handlers::user::get_user_invite_details_handler::get_user_invite_details_handler;
use crate::api::handlers::user::get_users_by_realm_handler::get_users_by_realm_handler;
use crate::api::handlers::user::invite_user_handler::invite_user_handler;
use crate::api::handlers::user::register_user_handler::register_user_handler;
use crate::api::handlers::user::update_user_handler::update_user_handler;
use crate::app_state::AppState;
use crate::domain::services::auth::authentication::AuthenticatedUser;
use crate::domain::services::auth::authorization::authorize_user;
use axum::middleware::from_extractor_with_state;
use axum::routing::{delete, post, put};
use axum::{Router, middleware, routing::get};
use std::sync::Arc;
use tower_cookies::CookieManagerLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub fn create_router(app_state: Arc<AppState>) -> Router {
    // clone the state for the middleware because with_state will move the original
    let middleware_state = app_state.clone();

    let permission_routes = Router::new()
        .route("/{permission_id}", get(get_permission_by_id_handler))
        .route("/", get(get_permissions_by_realm_handler))
        .route("/client/{client_id}", post(create_permission_handler))
        .route(
            "/client/{client_id}",
            get(get_permissions_by_client_handler),
        )
        .route("/{permission_id}", put(update_permission_handler))
        .route("/{permission_id}", delete(delete_permission_handler));

    let client_routes = Router::new()
        .route("/{client_id}", get(get_client_by_id_handler))
        .route("/", get(get_clients_by_realm_handler))
        .route("/create", post(create_client_handler))
        .route("/{client_id}", put(update_client_handler))
        .route("/{client_id}", delete(delete_client_handler))
        .route(
            "/{client_id}/redirect_url/create",
            post(create_redirect_url_handler),
        )
        .route(
            "/{client_id}/redirect_url",
            get(get_redirect_urls_by_client_handler),
        )
        .route(
            "/{client_id}/redirect_url/{redirect_url_id}",
            delete(delete_redirect_url_handler),
        )
        .route(
            "/{client_id}/origin_url/create",
            post(create_origin_url_handler),
        )
        .route(
            "/{client_id}/origin_url",
            get(get_origin_urls_by_client_handler),
        )
        .route(
            "/{client_id}/origin_url/{origin_url_id}",
            delete(delete_origin_url_handler),
        );

    let user_routes = Router::new()
        .route("/{user_id}", get(get_user_by_id_handler))
        .route("/", get(get_users_by_realm_handler))
        .route("/{user_id}", put(update_user_handler))
        .route("/{user_id}", delete(delete_user_handler))
        .route(
            "/{user_id}/permission",
            post(assign_user_permission_handler),
        )
        .route("/{user_id}/permission", get(get_user_permissions_handler))
        .route(
            "/{user_id}/permission/{permission_id}",
            delete(remove_user_permission_handler),
        )
        .route(
            "/{user_id}/available-permissions",
            get(get_user_available_permissions_handler),
        )
        .route("/invite", post(invite_user_handler))
        .route("/register", post(register_user_handler));

    let group_routes = Router::new()
        .route("/{group_id}", get(get_group_by_id_handler))
        .route("/", get(get_groups_by_realm_handler))
        .route("/create", post(create_group_handler))
        .route("/{group_id}", put(update_group_handler))
        .route("/{group_id}", delete(delete_group_handler));

    let admin_router = Router::new()
        .route("/", get(get_admins_by_realm_handler))
        .route("/invite", post(invite_admin_handler))
        .route("/{admin_id}", get(get_admin_by_id_handler))
        .route("/{admin_id}", put(update_admin_handler))
        .route("/{admin_id}", delete(delete_admin_handler));

    let auth = Router::new()
        .route("/login", post(login_handler))
        .route("/logout", post(logout_admin_handler))
        .route("/refresh", post(refresh_handler))
        .route("/mfa/verify", post(verify_mfa_handler))
        .route("/user/invite/{token}", get(get_user_invite_details_handler))
        .route(
            "/admin/invite/{token}",
            get(get_admin_invite_details_handler),
        )
        .route("/admin/register", post(register_admin_handler))
        .route("/request-password-reset", post(request_password_reset_handler))
        .route("/reset-password", post(reset_password_handler));

    let protected_auth = Router::new()
        .route("/identity", get(identity_handler))
        .layer(
            from_extractor_with_state::<AuthenticatedUser, Arc<AppState>>(middleware_state.clone()),
        )
        .layer(middleware::from_fn_with_state(
            app_state.clone(),
            authorize_user,
        ));

    let protocol_routes = Router::new()
        .route("/openid-connect/auth", get(oidc_auth_handler))
        .route("/openid-connect/token", post(oidc_token_handler))
        .route("/openid-connect/logout", post(oidc_logout_handler))
        .route("/openid-connect/certs", get(oidc_certs_handler))
        .route("/login", post(oidc_login_handler))
        .route("/mfa/verify", post(oidc_mfa_verify_handler))
        .layer(CookieManagerLayer::new());

    let realm_routes = Router::new()
        .nest("/user", user_routes)
        .nest("/group", group_routes)
        .nest("/permission", permission_routes)
        .nest("/client", client_routes)
        .nest("/admin", admin_router)
        .route("/", get(get_realm_by_id_handler))
        .route("/", put(update_realm_handler))
        .route("/", delete(delete_realm_handler))
        .layer(
            from_extractor_with_state::<AuthenticatedUser, Arc<AppState>>(middleware_state.clone()),
        )
        .layer(middleware::from_fn_with_state(
            app_state.clone(),
            authorize_user,
        ));

    Router::new()
        .route("/hello", get(hello_handler))
        .route("/realm/create", post(create_realm_handler))
        .route("/realm", get(get_all_realms_handler))
        .nest("/realm/{realm_id}", realm_routes)
        .route("/user/invite/{token}", get(get_user_invite_details_handler))
        .nest("/realm/{realm_id}/protocol", protocol_routes)
        .route("/user/invite/{token}", get(get_invite_details_handler))
        .route("/user/register", post(register_user_handler))
        .nest("/auth", auth)
        .nest("/auth", protected_auth)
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
