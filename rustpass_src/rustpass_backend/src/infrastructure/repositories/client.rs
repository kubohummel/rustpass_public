use crate::api::models::client::Client;
use crate::infrastructure::dtos::client::{CreateClientDto, UpdateClientDto};
use tokio_postgres::Error;
use uuid::Uuid;

pub async fn get_client(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<Client>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, created_at, name, description \
             FROM \"client\" WHERE id = $1",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_client_with_redirect_and_origin_uris(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<crate::domain::models::client::Client>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, created_at, name, description \
             FROM \"client\" WHERE id = $1",
            &[&id],
        )
        .await?;

    let urls = client
        .query("SELECT url FROM redirect_url WHERE client_id = $1", &[&id])
        .await?;
    let origin_urls = client
        .query(
            "SELECT url \
             FROM origin_url WHERE client_id = $1",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => {
            let client = try_from_row(&row)?;

            let mut client = crate::domain::models::client::Client::from(client);

            client.redirect_uris = urls
                .iter()
                .map(|r| r.try_get("url"))
                .collect::<Result<_, _>>()?;
            client.origin_uris = origin_urls
                .iter()
                .map(|r| r.try_get("url"))
                .collect::<Result<_, _>>()?;

            Ok(Some(client))
        }
        None => Ok(None),
    }
}

pub async fn create_client(
    dto: CreateClientDto,
    client: &tokio_postgres::Client,
) -> Result<Client, Error> {
    let row = client
        .query_one(
            "INSERT INTO \"client\" (realm_id, name, description) \
             VALUES ($1, $2, $3) \
             RETURNING id, realm_id, created_at, name, description",
            &[&dto.realm_id, &dto.name, &dto.description],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_client(id: Uuid, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM \"client\" WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

pub async fn update_client(
    id: Uuid,
    dto: UpdateClientDto,
    client: &tokio_postgres::Client,
) -> Result<Client, Error> {
    let row = client
        .query_one(
            "UPDATE \"client\" SET name = $1, description = $2 \
             WHERE id = $3 \
             RETURNING id, realm_id, created_at, name, description",
            &[&dto.name, &dto.description, &id],
        )
        .await?;

    try_from_row(&row)
}

pub async fn get_clients_by_realm(
    realm_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<Client>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_at, name, description \
             FROM \"client\" \
             WHERE realm_id = $1 \
             ORDER BY name ASC",
            &[&realm_id],
        )
        .await?;

    let mut clients = Vec::new();
    for row in rows {
        clients.push(try_from_row(&row)?);
    }

    Ok(clients)
}

pub async fn get_all_clients(client: &tokio_postgres::Client) -> Result<Vec<Client>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_at, name, description \
             FROM \"client\" \
             ORDER BY name ASC",
            &[],
        )
        .await?;

    let mut clients = Vec::new();
    clients.reserve(rows.len());

    for row in rows {
        clients.push(try_from_row(&row)?);
    }

    Ok(clients)
}

pub async fn get_all_clients_by_realm(
    client: &tokio_postgres::Client,
    realm_id: Uuid,
) -> Result<Vec<Client>, Error> {
    let rows = client
        .query(
            "SELECT id, realm_id, created_at, name, description \
             FROM \"client\" \
             WHERE realm_id = $1 \
             ORDER BY name ASC",
            &[&realm_id],
        )
        .await?;

    let mut clients = Vec::new();
    clients.reserve(rows.len());

    for row in rows {
        clients.push(try_from_row(&row)?);
    }

    Ok(clients)
}

fn try_from_row(row: &tokio_postgres::Row) -> Result<Client, Error> {
    Ok(Client {
        id: row.try_get("id")?,
        realm_id: row.try_get("realm_id")?,
        created_at: row.try_get("created_at")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
    })
}
