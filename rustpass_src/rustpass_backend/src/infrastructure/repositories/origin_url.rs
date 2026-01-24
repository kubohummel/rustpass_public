use crate::domain::models::origin_url::origin_url::OriginUrl;
use crate::infrastructure::dtos::origin_url::create_origin_url_dto::CreateOriginUrlDto;
use tokio_postgres::{Error, Row};
use uuid::Uuid;

pub async fn get_origin_url(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<OriginUrl>, Error> {
    let row = client
        .query_opt(
            "SELECT id, client_id, url \
             FROM origin_url WHERE id = $1",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_origin_urls_by_client(
    client_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<OriginUrl>, Error> {
    let rows = client
        .query(
            "SELECT id, client_id, url \
             FROM origin_url WHERE client_id = $1",
            &[&client_id],
        )
        .await?;

    let mut origin_urls = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        origin_urls.push(try_from_row(row)?);
    }
    Ok(origin_urls)
}

pub async fn create_origin_url(
    origin_url: CreateOriginUrlDto,
    client: &tokio_postgres::Client,
) -> Result<OriginUrl, Error> {
    let row = client
        .query_one(
            "INSERT INTO origin_url (client_id, url) \
             VALUES ($1, $2) \
             RETURNING id, client_id, url",
            &[&origin_url.client_id, &origin_url.url],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_origin_url(id: Uuid, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM origin_url WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

fn try_from_row(row: &Row) -> Result<OriginUrl, Error> {
    Ok(OriginUrl {
        id: row.try_get("id")?,
        client_id: row.try_get("client_id")?,
        url: row.try_get("url")?,
    })
}
