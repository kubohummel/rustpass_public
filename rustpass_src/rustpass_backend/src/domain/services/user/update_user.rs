use crate::domain::models::user::User;
use crate::infrastructure::dtos::user::update_user_dto::UpdateUserDto;
use crate::infrastructure::repositories::user as user_repo;
use tokio_postgres::Client;
use uuid::Uuid;

pub async fn update_user_profile(
    user_id: Uuid,
    dto: UpdateUserDto,
    db_client: &Client,
) -> Result<User, tokio_postgres::Error> {
    user_repo::update_user_names(user_id, dto, db_client).await
}
