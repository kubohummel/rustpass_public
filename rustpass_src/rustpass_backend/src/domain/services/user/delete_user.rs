use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use std::sync::Arc;
use uuid::Uuid;

pub async fn delete_user(state: Arc<AppState>, user_id: Uuid) -> Result<(), UserError> {
    let client = state.pool.get().await?;

    crate::infrastructure::repositories::user::delete_user(user_id, &client).await?;

    Ok(())
}
