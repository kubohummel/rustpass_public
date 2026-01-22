use crate::domain::enums::roles::UserRole;
use crate::domain::models::user::User;
use crate::infrastructure::dtos::user::create_user_dto::CreateUserDto;
use tokio_postgres::{Error, Row};
use uuid::Uuid;

pub async fn get_user(id: Uuid, client: &tokio_postgres::Client) -> Result<Option<User>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, role_id, username, email, password_hash, first_name, last_name, created_at, created_by \
             FROM \"user\" WHERE id = $1 AND delete_flag = false",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_users_by_realm(
    realm_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<User>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, role_id, username, email, password_hash, first_name, last_name, created_at, created_by \
             FROM \"user\" WHERE realm_id = $1 AND delete_flag = false",
            &[&realm_id],
        )
        .await?;

    let mut users = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        users.push(try_from_row(row)?);
    }
    Ok(users)
}

pub async fn create_user(
    user: CreateUserDto,
    client: &tokio_postgres::Client,
) -> Result<User, Error> {
    let role_id = user.role as i64;
    let row = client
        .query_one(
            "INSERT INTO \"user\" (realm_id, role_id, username, email, password_hash, first_name, last_name, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             RETURNING id, realm_id, role_id, username, email, password_hash, first_name, last_name, created_at, created_by",
            &[
                &user.realm_id,
                &role_id,
                &user.username,
                &user.email,
                &user.password_hash,
                &user.first_name,
                &user.last_name,
                &user.created_by,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn update_user(
    id: Uuid,
    user: CreateUserDto,
    client: &tokio_postgres::Client,
) -> Result<User, Error> {
    let role_id = user.role as i64;
    let row = client
        .query_one(
            "UPDATE \"user\" SET realm_id = $1, role_id = $2, username = $3, email = $4, \
             password_hash = $5, first_name = $6, last_name = $7 WHERE id = $8 AND delete_flag = false  \
             RETURNING id, realm_id, role_id, username, email, password_hash, first_name, last_name, created_at, created_by",
            &[
                &user.realm_id,
                &role_id,
                &user.username,
                &user.email,
                &user.password_hash,
                &user.first_name,
                &user.last_name,
                &id,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_user(id: Uuid, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute(
            "UPDATE \"user\" SET delete_flag = true, username = '', email = '' WHERE id = $1",
            &[&id],
        )
        .await?;
    Ok(())
}

pub async fn get_user_by_username(
    username: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<User>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, role_id, username, email, password_hash, first_name, last_name, created_at, created_by \
             FROM \"user\" WHERE username = $1",
            &[&username],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_user_by_email(
    email: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<User>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, role_id, username, email, password_hash, first_name, last_name, created_at, created_by \
             FROM \"user\" WHERE email = $1 AND delete_flag = false",
            &[&email],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

fn try_from_row(row: &Row) -> Result<User, Error> {
    let role_id_i64: i64 = row.try_get("role_id")?;
    let role_id = match role_id_i64 {
        1 => UserRole::SystemAdmin,
        2 => UserRole::Admin,
        _ => UserRole::User,
    };

    Ok(User {
        id: row.try_get("id")?,
        realm_id: row.try_get("realm_id")?,
        role_id,
        username: row.try_get("username")?,
        email: row.try_get("email")?,
        password_hash: row.try_get("password_hash")?,
        first_name: row.try_get("first_name")?,
        last_name: row.try_get("last_name")?,
        created_at: row.try_get("created_at")?,
        created_by: row.try_get("created_by")?,
    })
}
