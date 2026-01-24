use crate::domain::models::user::User;
use crate::infrastructure::dtos::user::create_user_dto::CreateUserDto;
use crate::infrastructure::dtos::user::update_user_dto::UpdateUserDto;
use tokio_postgres::{Error, Row};
use uuid::Uuid;

pub mod update_user_password;
pub mod get_user_by_email;

pub async fn get_user(id: Uuid, client: &tokio_postgres::Client) -> Result<Option<User>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, email, password_hash, first_name, last_name, created_at, created_by \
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
            "SELECT id, realm_id, email, password_hash, first_name, last_name, created_at, created_by \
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
    let row = client
        .query_one(
            "INSERT INTO \"user\" (realm_id, email, password_hash, first_name, last_name, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING id, realm_id, email, password_hash, first_name, last_name, created_at, created_by",
            &[
                &user.realm_id,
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
    let row = client
        .query_one(
            "UPDATE \"user\" SET realm_id = $1, email = $2, \
             password_hash = $3, first_name = $4, last_name = $5 WHERE id = $6 AND delete_flag = false  \
             RETURNING id, realm_id, email, password_hash, first_name, last_name, created_at, created_by",
            &[
                &user.realm_id,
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

pub async fn update_user_names(
    id: Uuid,
    user: UpdateUserDto,
    client: &tokio_postgres::Client,
) -> Result<User, Error> {
    let row = client
        .query_one(
            "UPDATE \"user\" SET first_name = $1, last_name = $2 \
             WHERE id = $3 AND delete_flag = false \
             RETURNING id, realm_id, email, password_hash, first_name, last_name, created_at, created_by",
            &[&user.first_name, &user.last_name, &id],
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

pub async fn get_user_by_email_internal(
    email: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<User>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, email, password_hash, first_name, last_name, created_at, created_by \
             FROM \"user\" WHERE email = $1 AND delete_flag = false",
            &[&email],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub fn try_from_row(row: &Row) -> Result<User, Error> {
    Ok(User {
        id: row.try_get("id")?,
        realm_id: row.try_get("realm_id")?,
        email: row.try_get("email")?,
        password_hash: row.try_get("password_hash")?,
        first_name: row.try_get("first_name")?,
        last_name: row.try_get("last_name")?,
        created_at: row.try_get("created_at")?,
        created_by: row.try_get("created_by")?,
    })
}
