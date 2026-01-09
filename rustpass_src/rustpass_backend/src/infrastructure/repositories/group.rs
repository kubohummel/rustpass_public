use crate::domain::models::group::Group;
use crate::infrastructure::dtos::create_group_dto::CreateGroupDto;
use tokio_postgres::Error;

pub async fn get_group(id: i64, client: &tokio_postgres::Client) -> Result<Option<Group>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, created_by, created_at, name, description \
            FROM \"group\" WHERE id = $1",
            &[&id],
        )
    .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_groups_by_realm(
    realm_id: i64,
    client: &tokio_postgres::Client
) -> Result<Vec<Group>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_by, created_at, name, description \
            FROM \"group\" WHERE realm_id = $1",
            &[&realm_id],
        )
        .await?;

    let mut groups: Vec<Group> = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        groups.push(try_from_row(row)?);
    }
    Ok(groups)
}

pub async fn create_group(
    group: CreateGroupDto,
    client: &tokio_postgres::Client,
) -> Result<Group, Error> {
    let row = client
        .query_one(
            "INSERT INTO \"group\" (realm_id, created_by, name, description) \
            VALUES ($1, $2, $3, $4) \
            RETURNING id, realm_id, created_by, created_at, name, description",
            &[
                &group.realm_id,
                &group.created_by,
                &group.name,
                &group.description,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn update_group(
    id: i64,
    group: CreateGroupDto,
    client: &tokio_postgres::Client,
) -> Result<Group, Error> {
    let row = client
        .query_one(
            "UPDATE \"group\" SET realm_id = $1, name = $2, description = $3, \
            WHERE id = $4 \
            RETURNING id, realm_id, created_by, created_at, name, description",
            &[
                &group.realm_id,
                &group.name,
                &group.description,
                &id,
            ],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_group(id: i64, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM group WHERE id = $1", &[&id])
        .await?;

    Ok(())
}

fn try_from_row(row: &tokio_postgres::Row) -> Result<Group, Error> {
    Ok(Group {
        id: row.try_get("id")?,
        realm_id: row.try_get("realm_id")?,
        created_by: row.try_get("created_by")?,
        created_at: row.try_get("created_at")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
    })
}