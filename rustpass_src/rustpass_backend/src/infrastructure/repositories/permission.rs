use crate::domain::models::permission::Permission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use tokio_postgres::{Error, Row};

pub async fn get_permission(
    id: i64,
    client: &tokio_postgres::Client,
) -> Result<Option<Permission>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, created_by, created_at, name, description \
             FROM permission WHERE id = $1",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_permissions_by_realm(
    realm_id: i64,
    client: &tokio_postgres::Client,
) -> Result<Vec<Permission>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_by, created_at, name, description \
             FROM permission WHERE realm_id = $1",
            &[&realm_id],
        )
        .await?;

    let mut permissions = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        permissions.push(try_from_row(row)?);
    }
    Ok(permissions)
}

pub async fn create_permission(
    permission: CreatePermissionDto,
    client: &tokio_postgres::Client,
) -> Result<Permission, Error> {
    let row = client
        .query_one(
            "INSERT INTO permission (realm_id, created_by, name, description) \
             VALUES ($1, $2, $3, $4) \
             RETURNING id, realm_id, created_by, created_at, name, description",
            &[
                &permission.realm_id,
                &permission.created_by,
                &permission.name,
                &permission.description,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn update_permission(
    id: i64,
    permission: CreatePermissionDto,
    client: &tokio_postgres::Client,
) -> Result<Permission, Error> {
    let row = client
        .query_one(
            "UPDATE permission SET realm_id = $1, created_by = $2, name = $3, description = $4, \
             RETURNING id, realm_id, created_by, created_at, name, description",
            &[
                &permission.realm_id,
                &permission.created_by,
                &permission.name,
                &permission.description,
                &id,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_permission(id: i64, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM permission WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

fn try_from_row(row: &Row) -> Result<Permission, Error> {
    Ok(Permission {
        id: row.try_get("id")?,
        realm_id: row.try_get("realm_id")?,
        created_by: row.try_get("created_by")?,
        created_at: row.try_get("created_at")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
    })
}
