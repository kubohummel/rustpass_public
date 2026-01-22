use crate::domain::models::user_permission::UserPermission;
use tokio_postgres::{Error, Row};
use uuid::Uuid;

pub async fn assign_user_permission(
    user_permission: UserPermission,
    client: &tokio_postgres::Client,
) -> Result<UserPermission, Error> {
    let row = client
        .query_one(
            "INSERT INTO user_permission (user_id, permission_id, created_by) \
             VALUES ($1, $2, $3) \
             RETURNING user_id, permission_id, created_by, created_at",
            &[
                &user_permission.user_id,
                &user_permission.permission_id,
                &user_permission.created_by,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn get_user_permissions(
    user_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<UserPermission>, Error> {
    let rows = client
        .query(
            "SELECT user_id, permission_id, created_by, created_at \
             FROM user_permission WHERE user_id = $1",
            &[&user_id],
        )
        .await?;

    let mut permissions = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        permissions.push(try_from_row(row)?);
    }
    Ok(permissions)
}

pub async fn get_permission_users(
    permission_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<UserPermission>, Error> {
    let rows = client
        .query(
            "SELECT user_id, permission_id, created_by, created_at \
             FROM user_permission WHERE permission_id = $1",
            &[&permission_id],
        )
        .await?;

    let mut permissions = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        permissions.push(try_from_row(row)?);
    }
    Ok(permissions)
}

pub async fn get_user_permission(
    user_id: Uuid,
    permission_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<UserPermission>, Error> {
    let row = client
        .query_opt(
            "SELECT user_id, permission_id, created_by, created_at \
             FROM user_permission WHERE user_id = $1 AND permission_id = $2",
            &[&user_id, &permission_id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn delete_user_permission(
    user_id: Uuid,
    permission_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    client
        .execute(
            "DELETE FROM user_permission WHERE user_id = $1 AND permission_id = $2",
            &[&user_id, &permission_id],
        )
        .await?;
    Ok(())
}

fn try_from_row(row: &Row) -> Result<UserPermission, Error> {
    Ok(UserPermission {
        user_id: row.try_get("user_id")?,
        permission_id: row.try_get("permission_id")?,
        created_by: row.try_get("created_by")?,
    })
}
