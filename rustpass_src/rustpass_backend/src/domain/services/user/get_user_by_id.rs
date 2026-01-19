use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::models::user::User;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_user_by_id(
    state: Arc<AppState>,
    user_id: Uuid,
) -> Result<Option<User>, UserError> {
    let db_conn = state.pool.get().await?;
    let user = repositories::user::get_user(user_id, &db_conn).await?;

    Ok(user)
}
