use crate::domain::models::permission::permission::Permission;
use crate::domain::models::permission::update_permission::UpdatePermission;
use crate::infrastructure::dtos::permission::create_permission_dto::CreatePermissionDto;
use deadpool_postgres::Client;
use tokio_postgres::{Error, Row};
use uuid::Uuid;

pub async fn get_permission(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<Permission>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, created_by, created_at, name, description, client_id \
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
    realm_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<Permission>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_by, created_at, name, description, client_id \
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

pub async fn get_permissions_by_client(
    client_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<Permission>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_by, created_at, name, description, client_id \
             FROM permission WHERE client_id = $1",
            &[&client_id],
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
            "INSERT INTO permission (realm_id, created_by, name, description, client_id) \
             VALUES ($1, $2, $3, $4, $5) \
             RETURNING id, realm_id, created_by, created_at, name, description, client_id",
            &[
                &permission.realm_id,
                &permission.created_by,
                &permission.name,
                &permission.description,
                &permission.client_id,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn update_permission(
    permission: UpdatePermission,
    client: &tokio_postgres::Client,
) -> Result<Permission, Error> {
    let row = client
        .query_one(
            "UPDATE permission \
             SET name = $1, description = $2 \
             WHERE id = $3 \
             RETURNING id, realm_id, created_by, created_at, name, description, client_id",
            &[&permission.name, &permission.description, &permission.id],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_permission(id: Uuid, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM permission WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

#[allow(dead_code)]
pub async fn get_all_user_permissions(
    client: Client,
    user_id: Uuid,
) -> Result<Vec<Permission>, Error> {
    let permission = client
        .query(
            "SELECT DISTINCT
                          p.id,
                          p.name,
                          p.description,
                          p.created_by,
                          p.realm_id
                        FROM permission p
                        JOIN user_permission up
                          ON up.permission_id = p.id
                        WHERE up.user_id = $1
                        UNION
                        SELECT DISTINCT
                          p.id,
                          p.name,
                          p.description,
                          p.created_by,
                          p.realm_id
                        FROM permission p
                        JOIN group_permission gp
                          ON gp.permission_id = p.id
                        JOIN user_group ug
                          ON ug.group_id = gp.group_id
                        WHERE ug.user_id = $1;",
            &[&user_id],
        )
        .await?;
    let mut permissions = Vec::new();
    for row in permission {
        permissions.push(try_from_row(&row)?);
    }

    Ok(permissions)
}

fn try_from_row(row: &Row) -> Result<Permission, Error> {
    Ok(Permission {
        id: row.try_get("id")?,
        realm_id: row.try_get("realm_id")?,
        created_by: row.try_get("created_by")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
        client_id: row.try_get("client_id")?,
    })
}
