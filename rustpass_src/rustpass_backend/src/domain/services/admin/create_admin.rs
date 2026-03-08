use crate::api::models::admin::Admin;
use crate::app_state::AppState;
use crate::domain::errors::admin_error::AdminError;
use crate::infrastructure::dtos::admin::CreateAdminDto;
use crate::infrastructure::repositories;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use std::sync::Arc;

pub async fn create_admin(
    state: Arc<AppState>,
    data: CreateAdminDto,
) -> Result<Admin, AdminError> {
    let db_conn = state.pool.get().await?;

    // Verify realm exists
    let realm = repositories::realm::get_realm(data.realm_id, &db_conn).await?;
    if realm.is_none() {
        return Err(AdminError::RealmNotFound(data.realm_id));
    }

    // Hash the password using Argon2
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(data.password.as_bytes(), &salt)
        .map_err(|_e| {
            AdminError::DatabaseQueryError(
                tokio_postgres::Error::__private_api_timeout()
            )
        })?
        .to_string();

    let admin = crate::domain::models::admin::Admin {
        id: uuid::Uuid::new_v4(),
        realm_id: Some(data.realm_id),
        email: data.email,
        first_name: data.first_name,
        last_name: data.last_name,
        role: data.role,
        created_at: chrono::Utc::now().naive_utc(),
        password_hash,
    };

    let created_admin = repositories::admin::create_admin(&admin, &db_conn).await?;

    Ok(Admin::from(created_admin))
}
