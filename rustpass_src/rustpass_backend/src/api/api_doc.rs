use crate::api::handlers::{admin, auth, client, group, permission, realm, user};
use crate::api::models::admin::Admin;
use crate::api::models::auth::auth::{AuthResult, LoginRequest};
use crate::api::models::auth::identity_response::IdentityResponse;
use crate::api::models::auth::token_exchange::{TokenExchangeRequest, TokenExchangeResponse};
use crate::api::models::client::Client;
use crate::api::models::group::create_group_request::CreateGroupRequest;
use crate::api::models::group::group_response::GroupResponse;
use crate::api::models::permission::create_permission_request::CreatePermissionRequest;
use crate::api::models::permission::update_permission_request::UpdatePermissionRequest;
use crate::api::models::realm::realm::Realm;
use crate::api::models::user::user::UserResponse;
use crate::domain::models::permission::permission::Permission;
use crate::infrastructure::dtos::admin::{CreateAdminDto, UpdateAdminDto};
use crate::infrastructure::dtos::client::{CreateClientDto, UpdateClientDto};
use crate::infrastructure::dtos::create_realm_dto::CreateRealmDto;

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

#[derive(OpenApi)]
#[openapi(
    paths(
        user::get_user_by_id_handler::get_user_by_id_handler,
        user::delete_user_handler::delete_user_handler,
        user::get_users_by_realm_handler::get_users_by_realm_handler,
        user::update_user_handler::update_user_handler,
        user::invite_user_handler::invite_user_handler,
        user::register_user_handler::register_user_handler,

        realm::get_realm_by_id_handler::get_realm_by_id_handler,
        realm::create_realm_handler::create_realm_handler,
        realm::delete_realm_handler::delete_realm_handler,
        realm::update_realm_handler::update_realm_handler,

        group::create_group_handler::create_group_handler,
        group::get_group_by_id_handler::get_group_by_id_handler,
        group::get_groups_by_realm_handler::get_groups_by_realm_handler,
        group::update_group_handler::update_group_handler,
        group::delete_group_handler::delete_group_handler,

        permission::create_permission_handler::create_permission_handler,
        permission::update_permission_handler::update_permission_handler,
        permission::delete_permission_handler::delete_permission_handler,
        permission::get_permission_by_id_handler::get_permission_by_id_handler,
        permission::get_permissions_by_realm_handler::get_permissions_by_realm_handler,

        client::create_client_handler::create_client_handler,
        client::get_client_by_id_handler::get_client_by_id_handler,
        client::get_clients_by_realm_handler::get_clients_by_realm_handler,
        client::get_all_clients_handler::get_all_clients_handler,
        client::update_client_handler::update_client_handler,
        client::delete_client_handler::delete_client_handler,

        auth::login_handler::login_handler,
        auth::refresh_handler::refresh_handler,
        auth::identity_handler::identity_handler,
        auth::get_invite_details_handler::get_invite_details_handler,
        auth::token_exchange_handler::token_exchange_handler,

        admin::get_admin_by_id_handler::get_admin_by_id_handler,
        admin::get_admins_by_realm_handler::get_admins_by_realm_handler,
        admin::update_admin_handler::update_admin_handler,
        admin::delete_admin_handler::delete_admin_handler,

        crate::api::routes::hello_handler),
    components(schemas(
        CreateRealmDto,
        Realm,
        CreateGroupRequest,
        GroupResponse,
        CreatePermissionRequest,
        UpdatePermissionRequest,
        Permission,
        CreateClientDto,
        UpdateClientDto,
        Client,
        CreateAdminDto,
        UpdateAdminDto,
        Admin,
        LoginRequest,
        AuthResult,
        UserResponse,
        IdentityResponse,
        TokenExchangeRequest,
        TokenExchangeResponse,
    )),
    tags(
        (name = "user", description = "user controller"),
        (name = "hello", description = "hello controller"),
        (name = "realm", description = "realm controller"),
        (name = "group", description = "group controller"),
        (name = "permission", description = "permission controller"),
        (name = "client", description = "client controller"),
        (name = "admin", description = "admin controller"),
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().unwrap();
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}
