use uuid::Uuid;

use crate::domain::enums::roles::UserRole;
use crate::domain::models::admin::{Admin, AdminWithPassword, CreateAdmin};

pub mod get_admin_by_email;
pub mod update_admin_password;

pub async fn get_admin_by_id(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<Admin>, tokio_postgres::Error> {
    let row = client
        .query_opt(
            "SELECT id, role_id, email, first_name, last_name, created_at, realm_id, password_hash \
             FROM \"admin\" WHERE id = $1 AND delete_flag = false",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_admin_by_email_internal(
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

pub async fn get_admin_by_email_with_password(
    email: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<AdminWithPassword>, tokio_postgres::Error> {
    let row = client
        .query_opt(
            "SELECT id, role_id, email, first_name, last_name, created_at, realm_id, password_hash \
             FROM \"admin\" WHERE email = $1 AND delete_flag = false",
            &[&email],
        )
        .await?;

    match row {
        Some(row) => {
            let role: i64 = row.try_get("role_id")?;
            let role = match role {
                1 => UserRole::SystemAdmin,
                _ => UserRole::Admin,
            };

            Ok(Some(AdminWithPassword {
                id: row.try_get("id")?,
                role,
                email: row.try_get("email")?,
                first_name: row.try_get("first_name")?,
                last_name: row.try_get("last_name")?,
                created_at: row.try_get("created_at")?,
                realm_id: row.try_get("realm_id")?,
                password_hash: row.try_get("password_hash")?,
            }))
        }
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
    admin: &CreateAdmin,
    client: &tokio_postgres::Client,
) -> Result<Admin, tokio_postgres::Error> {
    let role_id = admin.role.clone() as i64;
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
                &role_id,
                &admin.password_hash,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn update_admin(
    id: Uuid,
    email: &str,
    first_name: &str,
    last_name: &str,
    role_id: i32,
    client: &tokio_postgres::Client,
) -> Result<Admin, tokio_postgres::Error> {
    let row = client
        .query_one(
            "UPDATE \"admin\" SET email = $1, first_name = $2, last_name = $3, role_id = $4 \
             WHERE id = $5 AND delete_flag = false \
             RETURNING id, role_id, email, first_name, last_name, created_at, realm_id",
            &[&email, &first_name, &last_name, &role_id, &id],
        )
        .await?;

    try_from_row(&row)
}

pub async fn get_admins_by_realm(
    realm_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<Admin>, tokio_postgres::Error> {
    let rows = client
        .query(
            "SELECT id, role_id, email, first_name, last_name, created_at, realm_id, password_hash \
             FROM \"admin\" WHERE (realm_id = $1 OR realm_id IS NULL) AND delete_flag = false \
             ORDER BY created_at DESC",
            &[&realm_id],
        )
        .await?;
    dbg!(&rows);
    rows.iter().map(|row| try_from_row(row)).collect()
}

pub fn try_from_row(row: &tokio_postgres::Row) -> Result<Admin, tokio_postgres::Error> {
    dbg!("KKOKOt");
    let role: i64 = row.try_get("role_id")?;
    let role = match role {
        1 => UserRole::SystemAdmin,
        _ => UserRole::Admin,
    };

    dbg!(&role);

    Ok(Admin {
        id: row.try_get("id")?,
        role,
        email: row.try_get("email")?,
        first_name: row.try_get("first_name")?,
        last_name: row.try_get("last_name")?,
        created_at: row.try_get("created_at")?,
        realm_id: row.try_get("realm_id")?,
    })
}
