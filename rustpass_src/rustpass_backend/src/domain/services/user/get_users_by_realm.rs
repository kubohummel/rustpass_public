use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use crate::domain::models::user::User;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_users_by_realm(
    state: Arc<AppState>,
    realm_id: Uuid,
) -> Result<Vec<User>, UserError> {
    let db_conn = state.pool.get().await?;

    let users = repositories::user::get_users_by_realm(realm_id, &db_conn).await?;

    Ok(users)
}
