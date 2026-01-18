use crate::app_state::AppState;
use crate::domain::errors::user_error::UserError;
use std::sync::Arc;

pub async fn delete_user(state: Arc<AppState>, user_id: i64) -> Result<(), UserError> {
    let client = state.pool.get().await?;

    crate::infrastructure::repositories::user::delete_user(user_id, &client).await?;

    Ok(())
}
