use crate::api::models::group::Group;
use crate::api::models::realm::Realm;
use crate::api::models::user::User;
use crate::infrastructure::dtos::create_group_dto::CreateGroupDto;
use crate::infrastructure::dtos::create_realm_dto::CreateRealmDto;
use crate::infrastructure::dtos::create_user_dto::CreateUserDto;
use crate::infrastructure::dtos::send_email_dto::SendEmailDto;

use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::handlers::user::create_user_handler::create_user_handler,
        crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler,
        crate::api::handlers::user::delete_user_handler::delete_user_handler,
        crate::api::handlers::user::get_users_by_realm_handler::get_users_by_realm_handler,
        crate::api::handlers::user::update_user_handler::update_user_handler,

        crate::api::handlers::realm::get_realm_by_id_handler::get_realm_by_id_handler,
        crate::api::handlers::realm::create_realm_handler::create_realm_handler,
        crate::api::handlers::realm::delete_realm_handler::delete_realm_handler,
        crate::api::handlers::realm::update_realm_handler::update_realm_handler,

        crate::api::handlers::group::create_group_handler::create_group_handler,
        crate::api::handlers::group::get_group_by_id_handler::get_group_by_id_handler,
        crate::api::handlers::group::get_groups_by_realm_handler::get_groups_by_realm_handler,
        crate::api::handlers::group::update_group_handler::update_group_handler,
        crate::api::handlers::group::delete_group_handler::delete_group_handler,

        crate::api::routes::hello_handler),
    components(schemas(CreateUserDto, User, CreateRealmDto, Realm, CreateGroupDto, Group)),
        crate::api::routes::hello_handler,
        crate::api::routes::mail_handler),
    components(schemas(CreateUserDto, User, CreateRealmDto, Realm, SendEmailDto)),
    tags(
        (name = "user", description = "user controller"),
        (name = "hello", description = "hello controller"),
        (name = "realm", description = "realm controller"),
        (name = "group", description = "group controller")
    )
)]
pub struct ApiDoc;
