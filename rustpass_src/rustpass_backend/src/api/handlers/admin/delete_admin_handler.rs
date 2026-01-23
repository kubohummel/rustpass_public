use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{api::errors::api_error::ApiError, app_state::AppState};

pub async fn delete_admin_statement(
    State(state): State<Arc<AppState>>,
    Path((_realm_id, admin_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    crate::domain::services::admin::delete_admin::delete_admin(state, admin_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
