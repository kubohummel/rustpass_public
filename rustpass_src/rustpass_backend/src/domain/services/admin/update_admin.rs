use crate::api::models::admin::admin_response::AdminResponse;
use crate::app_state::AppState;
use crate::domain::errors::admin_error::AdminError;
use crate::infrastructure::dtos::admin::UpdateAdminDto;
use crate::infrastructure::repositories;
use std::sync::Arc;
use uuid::Uuid;

pub async fn update_admin(
    state: Arc<AppState>,
    admin_id: Uuid,
    data: UpdateAdminDto,
) -> Result<AdminResponse, AdminError> {
    let db_conn = state.pool.get().await?;

    // Verify admin exists
    let existing_admin = repositories::admin::get_admin_by_id(admin_id, &db_conn).await?;
    if existing_admin.is_none() {
        return Err(AdminError::AdminNotFound(admin_id));
    }

    let updated_admin = repositories::admin::update_admin(
        admin_id,
        &data.email,
        &data.first_name,
        &data.last_name,
        data.role.clone() as i32,
        &db_conn,
    )
    .await?;

    Ok(AdminResponse::from(updated_admin))
}
