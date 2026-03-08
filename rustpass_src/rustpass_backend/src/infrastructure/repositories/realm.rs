use crate::domain::models::realm::Realm;
use crate::infrastructure::dtos::create_realm_dto::CreateRealmDto;
use tokio_postgres::Error;
use uuid::Uuid;

pub async fn get_realm(id: Uuid, client: &tokio_postgres::Client) -> Result<Option<Realm>, Error> {
    let row = client
        .query_opt(
            "SELECT id, created_at, name, description \
             FROM \"realm\" WHERE id = $1",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn create_realm(
    realm: CreateRealmDto,
    client: &tokio_postgres::Client,
) -> Result<Realm, Error> {
    let row = client
        .query_one(
            "INSERT INTO \"realm\" (name, description) \
             VALUES ($1, $2) \
             RETURNING id, created_at, name, description",
            &[&realm.name, &realm.description],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_realm(id: Uuid, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM \"realm\" WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

pub async fn update_realm(
    id: Uuid,
    realm: CreateRealmDto,
    client: &tokio_postgres::Client,
) -> Result<Realm, Error> {
    let row = client
        .query_one(
            "UPDATE \"realm\" SET name = $1, description = $2 \
             WHERE id = $3 \
             RETURNING id, created_at, name, description",
            &[&realm.name, &realm.description, &id],
        )
        .await?;

    try_from_row(&row)
}

pub async fn get_all_realms(client: &tokio_postgres::Client) -> Result<Vec<Realm>, Error> {
    let rows = client
        .query(
            "SELECT id, created_at, name, description \
        FROM \"realm\" \
        ORDER BY name ASC",
            &[],
        )
        .await?;

    let mut realms = Vec::new();
    for row in rows {
        realms.push(try_from_row(&row)?);
    }

    Ok(realms)
}

fn try_from_row(row: &tokio_postgres::Row) -> Result<Realm, Error> {
    Ok(Realm {
        id: row.try_get("id")?,
        created_at: row.try_get("created_at")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
    })
}
