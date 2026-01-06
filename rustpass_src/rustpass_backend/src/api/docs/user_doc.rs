use crate::domain::models::user::User;
use crate::infrastructure::dtos::create_user_dto::CreateUserDto;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(crate::api::handlers::user::create_user_handler::create_user_handler,
    crate::api::handlers::user::get_user_by_id_handler::get_user_by_id_handler),
    components(schemas(CreateUserDto, User)),
    tags(
        (name = "user", description = "user endpoints")
    )
)]
pub struct UserDoc;