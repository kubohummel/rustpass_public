use uuid::Uuid;

use crate::{
    domain::{enums::roles::UserRole, models::admin::Admin},
};

pub async fn get_admin_by_id(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<Admin>, tokio_postgres::Error> {
    let row = client
        .query_opt(
            "SELECT id, role_id, email, first_name, last_name, created_at, realm_id \
             FROM \"admin\" WHERE id = $1 AND delete_flag = false",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_admin_by_email(
    email: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<Admin>, tokio_postgres::Error> {
    let row = client
        .query_opt(
            "SELECT id, role_id, email, first_name, last_name, created_at, realm_id \
             FROM \"admin\" WHERE email = $1 AND delete_flag = false",
            &[&email],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn delete_admin(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<(), tokio_postgres::Error> {
    client
        .execute(
            "UPDATE \"admin\" SET delete_flag = true, email = '' WHERE id = $1",
            &[&id],
        )
        .await?;
    Ok(())
}

pub async fn create_admin(
    admin: &Admin,
    client: &tokio_postgres::Client,
) -> Result<Admin, tokio_postgres::Error> {
    let row = client
        .query_one(
            "INSERT INTO \"admin\" (realm_id, email, first_name, last_name, role_id, password_hash) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING id, role_id, email, first_name, last_name, created_at, realm_id",
            &[
                &admin.realm_id,
                &admin.email,
                &admin.first_name,
                &admin.last_name,
                &(admin.role.clone() as i32),
                &admin.password_hash,
            ],
        )
        .await?;

    try_from_row(&row)
}


pub fn try_from_row(row: &tokio_postgres::Row) -> Result<Admin, tokio_postgres::Error> {
    let role = row.try_get("role_id")?;
    let role = match role {
        1 => UserRole::SystemAdmin,
        _ => UserRole::Admin,
    };

    Ok(Admin {
        id: row.try_get("id")?,
        role,
        email: row.try_get("email")?,
        first_name: row.try_get("first_name")?,
        last_name: row.try_get("last_name")?,
        created_at: row.try_get("created_at")?,
        realm_id: row.try_get("realm_id")?,
        password_hash: row.try_get("password_hash")?,
    })
}
